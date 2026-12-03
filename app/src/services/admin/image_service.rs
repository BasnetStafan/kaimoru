//! Admin image pipeline.
//!
//! The upload store shared by every admin surface that
//! attaches images: product photos, blog covers and the
//! home hero picker store through here, and the
//! derivative backfill regenerates from here. An upload's
//! type is read from its magic bytes, never from the
//! client-supplied name or content-type header, and the
//! stored name is generated — the client's filename
//! never reaches a filesystem path.

use sqlx::PgPool;
use uuid::Uuid;

use crate::config::CONFIG;
use crate::error::AppError;
use crate::messages::IMAGE_FILE_REQUIRED_MESSAGE;
use crate::services::admin::audit_service;

/// Uploaded image ceiling: 20 MB — admins upload full-quality
/// photos. The upload route's body limit sits above this to
/// leave room for the multipart framing.
pub const MAX_IMAGE_BYTES: usize = 20 * 1024 * 1024;

/// One freshly stored upload: the generated filename and
/// the served path the upload endpoint answers with.
pub struct UploadedImage {
    /// Bare generated filename, e.g. `<uuid>.png`.
    pub filename: String,
    /// Served path, e.g. `/static/images/uploads/<uuid>.png`.
    pub path: String,
}

/// The uploads-store prefix every newly attached image path
/// carries. Attached images from before the gallery redesign
/// (the built-in assets) keep their own prefix and validate
/// through the attached list instead — never through this rule.
const UPLOADS_PREFIX: &str = "/static/images/uploads/";

/// Whether a submitted image path names a real file in the
/// uploads store. The name must be a bare generated filename —
/// no directory part, a raster extension the upload validation
/// accepts — and the file must exist: a crafted POST can
/// neither invent a path nor escape the uploads directory.
/// Shared with the home hero picker, which attaches images
/// from the same store under the same rule.
pub(crate) fn is_upload_path(path: &str) -> bool {
    let Some(name) = path.strip_prefix(UPLOADS_PREFIX) else {
        return false;
    };
    if name.is_empty() || name.contains('/') || name.contains('\\') {
        return false;
    }
    let is_raster = std::path::Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| ["png", "jpg", "webp", "gif"].contains(&e));
    is_raster
        && crate::routes::static_dir()
            .join("images")
            .join("uploads")
            .join(name)
            .is_file()
}

/// Why storing an uploaded image failed: a refusal whose
/// message the admin can act on, or an internal failure whose
/// detail was logged where it happened.
pub enum UploadError {
    /// The upload itself was refused (size or type); the
    /// message is shown to the admin as-is.
    Refused(String),
    /// A storage or audit failure; details are in the log.
    Internal,
}

/// Stores one uploaded product image and returns the
/// generated filename and the path the storefront serves.
///
/// The type is read from the file's magic bytes, never from
/// the client-supplied name or content-type header: PNG,
/// JPEG, WebP and GIF rasters only — SVG is refused, because
/// it is active content that would be served from the store's
/// own origin. The stored name is a fresh UUID with the
/// canonical extension for the detected type, prefixed
/// with the first five kept characters of the client's
/// file stem so the admin can recognise the image in
/// pickers (see stored_image_filename below). The audit
/// row commits after the write; if recording fails, the file
/// is removed again — there is no unrecorded mutation path.
pub async fn store_uploaded_image(
    pool: &PgPool,
    admin_id: i64,
    original_name: Option<&str>,
    bytes: &[u8],
) -> Result<UploadedImage, UploadError> {
    if bytes.is_empty() {
        return Err(UploadError::Refused(
            IMAGE_FILE_REQUIRED_MESSAGE.to_string(),
        ));
    }
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(UploadError::Refused(
            "画像は20MB以下にしてください".to_string(),
        ));
    }
    // Type comes from the magic bytes alone: a renamed file
    // keeps the type its bytes declare, and anything that is
    // not one of the four rasters is refused here.
    let Some(ext) = uploaded_image_extension(bytes) else {
        return Err(UploadError::Refused(
            "対応していない画像形式です（PNG / JPEG / WebP / GIF のみアップロードできます）"
                .to_string(),
        ));
    };
    let filename = stored_image_filename(original_name, ext);
    let uploads = crate::routes::static_dir().join("images").join("uploads");
    if let Err(e) = tokio::fs::create_dir_all(&uploads).await {
        tracing::error!("create uploads dir: {e}");
        return Err(UploadError::Internal);
    }
    // The UUID in the name is fresh, so no reader can know
    // the full path before this function returns it: a direct
    // write cannot be observed half-finished.
    let stored = uploads.join(&filename);
    if let Err(e) = tokio::fs::write(&stored, bytes).await {
        tracing::error!("write uploaded image: {e}");
        return Err(UploadError::Internal);
    }
    let recorded = async {
        let mut tx = pool.begin().await.map_err(|e| AppError::db("begin", e))?;
        audit_service::record(
            &mut tx,
            admin_id,
            "product.image_upload",
            "product_image",
            None,
        )
        .await?;
        tx.commit().await.map_err(|e| AppError::db("commit", e))?;
        Ok::<(), AppError>(())
    }
    .await;
    if let Err(e) = recorded {
        tracing::error!("audit uploaded image: {e}");
        let _ = tokio::fs::remove_file(&stored).await;
        return Err(UploadError::Internal);
    }
    // Derivatives are best-effort: the resized WebP
    // copies the storefront serves are generated off the async
    // workers, and a failure is only logged — the original is
    // stored, and every surface falls back to it when a
    // derivative is missing. GIFs are skipped: a still copy
    // would freeze the animation.
    if ext != "gif" {
        let stem = filename
            .rsplit_once('.')
            .map_or(filename.as_str(), |(stem, _)| stem)
            .to_string();
        let job = {
            let bytes = bytes.to_vec();
            let dir = uploads.clone();
            tokio::task::spawn_blocking(move || {
                generate_derivatives(&bytes, &dir, &stem, &DerivativeSpec::from_config())
            })
        };
        match job.await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => tracing::warn!("image derivatives for {filename}: {e}"),
            Err(e) => tracing::warn!("image derivative task for {filename}: {e}"),
        }
    }
    Ok(UploadedImage {
        path: format!("/static/images/uploads/{filename}"),
        filename,
    })
}

/// How the derivatives for one upload are generated
///: the two longest-edge caps and the JPEG quality.
pub struct DerivativeSpec {
    /// Longest edge of the thumbnail derivative, in pixels;
    /// zero skips the derivative.
    pub thumb_max_px: u32,
    /// Longest edge of the medium derivative, in pixels;
    /// zero skips the derivative.
    pub medium_max_px: u32,
    /// JPEG quality (1-100) for derivatives of JPEG sources.
    pub jpeg_quality: u8,
}

impl DerivativeSpec {
    /// The spec from the typed configuration.
    fn from_config() -> Self {
        Self {
            thumb_max_px: CONFIG.image_thumb_max_px,
            medium_max_px: CONFIG.image_medium_max_px,
            jpeg_quality: CONFIG.image_jpeg_quality,
        }
    }
}

/// Generates the resized derivatives for one stored upload
///: `<stem>_thumb.<dext>` and `<stem>_medium.<dext>`
/// beside the original in the uploads directory, each
/// capped at the spec's longest edge and never upscaled.
/// The encoding follows the source's family (the naming
/// rule lives in [`crate::util::image_paths`]): a JPEG source is
/// re-encoded as JPEG at the spec's quality — a lossless
/// copy of a photo stays needlessly large — while the
/// other rasters become lossless WebP, so transparency
/// survives. Synchronous CPU work — call it inside
/// `spawn_blocking`, never on an async worker. An error
/// names the step that failed; the caller logs it and
/// keeps the upload.
pub fn generate_derivatives(
    bytes: &[u8],
    uploads_dir: &std::path::Path,
    stem: &str,
    spec: &DerivativeSpec,
) -> Result<(), String> {
    let format = image::guess_format(bytes).map_err(|e| format!("sniff format failed: {e}"))?;
    let dext = crate::util::image_paths::derivative_ext_for(match format {
        image::ImageFormat::Jpeg => "jpg",
        image::ImageFormat::Png => "png",
        image::ImageFormat::WebP => "webp",
        _ => return Err(format!("unsupported source format: {format:?}")),
    });
    let img = image::load_from_memory(bytes).map_err(|e| format!("decode failed: {e}"))?;
    for (suffix, max_px) in [
        (crate::util::image_paths::THUMB_SUFFIX, spec.thumb_max_px),
        (crate::util::image_paths::MEDIUM_SUFFIX, spec.medium_max_px),
    ] {
        if max_px == 0 {
            continue;
        }
        let resized = resize_to_cap(&img, max_px);
        let mut buf = Vec::new();
        if format == image::ImageFormat::Jpeg {
            let encoder =
                image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, spec.jpeg_quality);
            resized
                .write_with_encoder(encoder)
                .map_err(|e| format!("encode {suffix} failed: {e}"))?;
        } else {
            resized
                .write_to(
                    &mut std::io::Cursor::new(&mut buf),
                    image::ImageFormat::WebP,
                )
                .map_err(|e| format!("encode {suffix} failed: {e}"))?;
        }
        let name = format!("{stem}{suffix}.{dext}");
        std::fs::write(uploads_dir.join(&name), &buf)
            .map_err(|e| format!("write {name} failed: {e}"))?;
    }
    Ok(())
}

/// The image scaled so its longest edge is at most
/// `max_px`, or the image itself when it already fits:
/// derivatives never upscale. A fitting image is borrowed,
/// not cloned - the pixel buffer is the largest allocation
/// in the derivative pass, and encoding only reads it.
fn resize_to_cap<'a>(
    img: &'a image::DynamicImage,
    max_px: u32,
) -> std::borrow::Cow<'a, image::DynamicImage> {
    if img.width() <= max_px && img.height() <= max_px {
        return std::borrow::Cow::Borrowed(img);
    }
    std::borrow::Cow::Owned(img.resize(max_px, max_px, image::imageops::FilterType::Lanczos3))
}

/// Builds the stored filename for an uploaded image: the
/// recognisable prefix from the client's original
/// filename, a fresh UUID, and the canonical extension
/// for the detected type.
///
/// The prefix is the first five kept characters of the
/// original file stem, where kept means alphanumeric or
/// `-`/`_` (a leading `-`/`_` run is dropped, so the name
/// never starts with one). Separators, dots, spaces and
/// every other character are dropped, so the prefix is
/// always one safe path component and can never smuggle
/// in an extension of its own. A name with no kept
/// characters (or no name at all) yields the bare UUID
/// form used before prefixes existed.
fn stored_image_filename(original_name: Option<&str>, ext: &str) -> String {
    let kept: String = original_name
        .and_then(|name| std::path::Path::new(name).file_stem())
        .and_then(|stem| stem.to_str())
        .unwrap_or("")
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
        .take(5)
        .collect();
    let prefix = kept.trim_start_matches(['-', '_']);
    let uuid = Uuid::new_v4();
    if prefix.is_empty() {
        format!("{uuid}.{ext}")
    } else {
        format!("{prefix}-{uuid}.{ext}")
    }
}

/// Returns the canonical extension for an uploaded image's
/// detected type, read from its magic bytes: PNG, JPEG, WebP
/// or GIF. `None` for anything else — including SVG, which is
/// markup, not a raster, and is never accepted as an upload.
fn uploaded_image_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some("png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("gif")
    } else if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && bytes[8..12].starts_with(b"WEBP") {
        Some("webp")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_each_raster_type_from_its_magic_bytes() {
        let png = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00];
        assert_eq!(uploaded_image_extension(&png), Some("png"));
        let jpeg = [0xFF, 0xD8, 0xFF, 0xE0, 0x00];
        assert_eq!(uploaded_image_extension(&jpeg), Some("jpg"));
        assert_eq!(uploaded_image_extension(b"GIF89a...."), Some("gif"));
        assert_eq!(uploaded_image_extension(b"GIF87a...."), Some("gif"));
        assert_eq!(
            uploaded_image_extension(b"RIFF\x24\x00\x00\x00WEBPVP8 "),
            Some("webp")
        );
    }

    #[test]
    fn refuses_svg_and_other_non_raster_bytes() {
        assert_eq!(
            uploaded_image_extension(b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>"),
            None
        );
        assert_eq!(uploaded_image_extension(b"plain text"), None);
        assert_eq!(uploaded_image_extension(b""), None);
        assert_eq!(
            uploaded_image_extension(b"RIFF\x24\x00\x00\x00WAVEfmt "),
            None
        );
    }

    #[test]
    fn upload_paths_must_stay_inside_the_uploads_store() {
        // A built-in asset is not an upload: only a product
        // that already carries it may keep it (via `attached`).
        assert!(!is_upload_path("/static/images/product-rust-tshirt.svg"));
        assert!(!is_upload_path("/static/images/uploads/../secret.png"));
        assert!(!is_upload_path("https://example.com/x.png"));
        assert!(!is_upload_path("/static/images/uploads/no-such-file.png"));
    }

    #[test]
    fn stored_name_prefixes_the_first_five_letters() {
        let name = stored_image_filename(Some("summer-shirt-front.png"), "png");
        assert!(name.starts_with("summe-"), "{name}");
        assert!(name.ends_with(".png"), "{name}");
    }

    #[test]
    fn stored_name_uses_the_detected_extension_not_the_clients() {
        let name = stored_image_filename(Some("photo.jpeg"), "png");
        assert!(name.starts_with("photo-"), "{name}");
        assert!(name.ends_with(".png"), "{name}");
        assert!(!name.contains(".jpeg"), "{name}");
    }

    #[test]
    fn stored_name_sanitises_a_traversal_filename() {
        let name = stored_image_filename(Some("../../evil.png"), "png");
        assert!(name.starts_with("evil-"), "{name}");
        assert!(!name.contains('/'), "{name}");
        assert!(!name.contains('\\'), "{name}");
    }

    #[test]
    fn stored_name_keeps_japanese_letters() {
        let name = stored_image_filename(Some("夏用シャツ正面.jpg"), "jpg");
        assert!(name.starts_with("夏用シャツ-"), "{name}");
    }

    #[test]
    fn stored_name_falls_back_to_the_bare_uuid() {
        for original in [None, Some("★★★.png"), Some("")] {
            let name = stored_image_filename(original, "png");
            let stem = name.strip_suffix(".png").expect("extension");
            assert!(Uuid::parse_str(stem).is_ok(), "{name}");
        }
    }
}
