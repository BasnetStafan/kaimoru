//! Storefront paths for uploaded product image derivatives.
//!
//! An uploaded original lives at
//! `/static/images/uploads/<name>.<ext>`; beside it the
//! upload hook writes two resized copies:
//! `<name>_thumb.<dext>` for cards and the detail gallery
//! strip, and `<name>_medium.<dext>` for the detail page's
//! main image (the original remains the lightbox view). The
//! derivative extension `<dext>` follows the original's
//! family: a JPEG original's derivatives stay JPEG (lossy,
//! at the configured quality — a lossless copy of a photo
//! stays needlessly large), while PNG and WebP originals
//! get lossless WebP derivatives so transparency survives.
//! This module is the one place that knows the naming
//! rule — the generator writes through it and the model
//! methods the templates call read through it, so the two
//! sides cannot drift apart.

/// File-name suffix of the card-sized derivative, appended
/// to the original's stem.
pub const THUMB_SUFFIX: &str = "_thumb";

/// File-name suffix of the detail-sized derivative.
pub const MEDIUM_SUFFIX: &str = "_medium";

/// URL prefix of the uploads directory: derivatives exist
/// only for images under it. Anything else (seed art, hero
/// images, external URLs) is served as it is.
pub const UPLOADS_PREFIX: &str = "/static/images/uploads/";

/// The placeholder served when a product has no image at
/// all. Templates must never emit an empty `src`: an empty attribute resolves to the page
/// itself and renders as a broken-image glyph with the
/// alt text spilled into the layout — and the app.js
/// error fallback cannot catch it, because it keys on
/// `/static/` paths.
pub const NO_IMAGE_PATH: &str = "/static/images/no-image.svg";

/// The derivative path for an uploaded image, or the path
/// itself when no derivative applies: non-upload paths,
/// GIFs (a still derivative would freeze the animation) and
/// names without a raster extension keep the original on
/// every surface. The browser still falls back to the
/// original when a derivative file is missing, so returning
/// a derivative path for an upload whose generation failed
/// is safe.
fn derivative_path(path: &str, suffix: &str) -> String {
    if path.is_empty() {
        return NO_IMAGE_PATH.to_string();
    }
    if !path.starts_with(UPLOADS_PREFIX) {
        return path.to_string();
    }
    let Some((stem, ext)) = path.rsplit_once('.') else {
        return path.to_string();
    };
    let ext = ext.to_ascii_lowercase();
    if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp") {
        return path.to_string();
    }
    format!("{stem}{suffix}.{}", derivative_ext_for(&ext))
}

/// The extension a derivative of the given source extension
/// carries: JPEG sources stay JPEG, the other raster
/// sources become WebP. The generator decides from the
/// decoded format and lands on the same rule, because the
/// stored name's extension always matches the bytes (the
/// upload endpoint names files by their magic bytes).
pub fn derivative_ext_for(source_ext: &str) -> &'static str {
    match source_ext.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" => "jpg",
        _ => "webp",
    }
}

/// The card-sized derivative path for a product image path.
pub fn thumb_path(path: &str) -> String {
    derivative_path(path, THUMB_SUFFIX)
}

/// The responsive `srcset` value for an image: the thumb
/// and medium derivatives with their width descriptors,
/// for the templates' `srcset` attributes. The descriptors
/// are the derivatives' longest-edge caps (the pipeline's
/// configured maxima), so for a non-square image the true
/// width is at most the descriptor — the browser's pick
/// stays conservative, never under-served. `None` when no
/// derivative applies (seed art, GIFs, the placeholder):
/// those templates emit no `srcset` at all and keep
/// serving the path itself, exactly as before.
pub fn srcset(path: &str, thumb_w: u32, medium_w: u32) -> Option<String> {
    if path.is_empty() {
        return None;
    }
    let thumb = thumb_path(path);
    if thumb == path {
        return None;
    }
    Some(format!(
        "{thumb} {thumb_w}w, {} {medium_w}w",
        medium_path(path)
    ))
}

/// The detail-sized derivative path for a product image path.
pub fn medium_path(path: &str) -> String {
    derivative_path(path, MEDIUM_SUFFIX)
}

#[cfg(test)]
mod tests {
    use super::{medium_path, srcset, thumb_path};

    #[test]
    fn srcset_lists_both_derivatives_with_their_caps() {
        assert_eq!(
            srcset("/static/images/uploads/a-b.jpg", 480, 1024),
            Some(
                "/static/images/uploads/a-b_thumb.jpg 480w, \
                 /static/images/uploads/a-b_medium.jpg 1024w"
                    .to_string()
            )
        );
        // No derivative, no srcset: seed art, GIFs, empty.
        assert_eq!(srcset("/static/images/hero.jpg", 480, 1024), None);
        assert_eq!(srcset("/static/images/uploads/anim.gif", 480, 1024), None);
        assert_eq!(srcset("", 480, 1024), None);
    }

    #[test]
    fn upload_paths_map_to_derivatives() {
        // A JPEG original's derivatives stay JPEG.
        let original = "/static/images/uploads/IMG_3-abc123.jpg";
        assert_eq!(
            thumb_path(original),
            "/static/images/uploads/IMG_3-abc123_thumb.jpg"
        );
        assert_eq!(
            medium_path(original),
            "/static/images/uploads/IMG_3-abc123_medium.jpg"
        );
        // PNG and WebP originals derive to WebP.
        assert_eq!(
            thumb_path("/static/images/uploads/a-b.png"),
            "/static/images/uploads/a-b_thumb.webp"
        );
        assert_eq!(
            thumb_path("/static/images/uploads/a-b.webp"),
            "/static/images/uploads/a-b_thumb.webp"
        );
        // Extension matching is case-insensitive.
        assert_eq!(
            thumb_path("/static/images/uploads/a-b.PNG"),
            "/static/images/uploads/a-b_thumb.webp"
        );
    }

    #[test]
    fn non_derivable_paths_pass_through() {
        // GIFs keep their animation on every surface.
        assert_eq!(
            thumb_path("/static/images/uploads/anim.gif"),
            "/static/images/uploads/anim.gif"
        );
        // Images outside the uploads directory are untouched.
        assert_eq!(
            thumb_path("/static/images/hero.jpg"),
            "/static/images/hero.jpg"
        );
        // A name with no extension is untouched.
        assert_eq!(
            medium_path("/static/images/uploads/noext"),
            "/static/images/uploads/noext"
        );
    }
}
