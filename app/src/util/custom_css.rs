//! Per-item custom CSS output safety (CMS_SPEC §10).
//!
//! A content page or blog post may carry its own CSS,
//! emitted as one `<style>` element in that item's head.
//! The text is the operator's, stored and served as
//! written — trusted input behind the content permission,
//! the HTML block's discipline. The one transformation at
//! render is breakout neutralisation: a `</style`
//! sequence inside the text would close the element early
//! and let whatever follows be parsed as page markup, so
//! every occurrence (any letter case) is written as
//! `<\/style`, which CSS reads as the same characters
//! inside a string or comment context and the HTML parser
//! never recognises as a close tag. Nothing else is
//! inspected or rewritten: the site's CSP
//! (`style-src 'self' 'unsafe-inline'`) already permits
//! the inline element and refuses external loads it might
//! reference (`@import`, `url(...)` to other origins fall
//! under `style-src`/`img-src 'self'`).

/// The custom CSS size cap, in characters: the HTML
/// block's budget — one item's extras never dwarf the
/// item itself.
pub const CUSTOM_CSS_MAX_CHARS: usize = 20_000;

/// The stored CSS made safe to place inside a `<style>`
/// element: `</style` in any case becomes `<\/style`.
/// Everything else passes through byte for byte.
pub fn style_safe(css: &str) -> String {
    // The needle is pure ASCII, and UTF-8 continuation
    // bytes never equal ASCII bytes, so a byte-level
    // case-insensitive scan aligns with the original
    // string's offsets exactly (a `to_lowercase` copy
    // would not: some characters change byte length when
    // lowercased).
    let needle: &[u8] = b"</style";
    let bytes = css.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len() + 8);
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'<'
            && bytes[i..]
                .windows(needle.len())
                .next()
                .is_some_and(|w| w.eq_ignore_ascii_case(needle))
        {
            out.extend_from_slice(b"<\\/style");
            i += needle.len();
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| css.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_css_passes_through() {
        let css = ".pb-hero { color: red; }";
        assert_eq!(style_safe(css), css);
    }

    #[test]
    fn breakout_sequences_are_neutralised_in_any_case() {
        let css = "a{}</style><script>alert(1)</script><STYLE>x</STYLE>";
        let out = style_safe(css);
        assert!(!out.to_lowercase().contains("</style"));
        assert!(out.contains("<\\/style><script>"));
        assert!(out.contains("<\\/style>"));
    }

    #[test]
    fn style_word_without_close_tag_is_untouched() {
        let css = "/* style */ .x::after { content: 'style'; }";
        assert_eq!(style_safe(css), css);
    }
}
