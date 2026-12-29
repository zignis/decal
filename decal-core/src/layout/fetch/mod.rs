//! Loading of remote images.

use crate::layout::CachedImage;
use log::warn;
use std::sync::Arc;
use usvg::ImageKind;

#[cfg(fetch_sync)]
pub(crate) use blocking::*;

#[cfg(all(feature = "fetch-async", target_arch = "wasm32"))]
pub(crate) use browser::*;

#[cfg(all(feature = "fetch-async", not(target_arch = "wasm32")))]
pub(crate) use native::*;

#[cfg(fetch_sync)]
mod blocking;

#[cfg(all(feature = "fetch-async", target_arch = "wasm32"))]
mod browser;

#[cfg(all(feature = "fetch-async", not(target_arch = "wasm32")))]
mod native;

/// Returns `true` if the image referenced by `href` is on a remote server.
pub(crate) fn is_remote_image(href: &str) -> bool {
    !href
        .trim_start()
        .get(..5)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("data:"))
}

/// Logs a warning if an image could not be loaded.
fn warn_on_failure(href: &str, image: Option<CachedImage>) -> Option<CachedImage> {
    if image.is_none() {
        warn!("failed to load image `{href}`");
    }

    image
}

/// Converts raw image data into [`CachedImage`].
fn to_cached_image(data: Arc<Vec<u8>>) -> Option<CachedImage> {
    if let Some(kind) = infer::get(&data) {
        match kind.mime_type() {
            "image/png" => return Some(CachedImage::Resolved(Box::new(ImageKind::PNG(data)))),
            "image/jpeg" => return Some(CachedImage::Resolved(Box::new(ImageKind::JPEG(data)))),
            "image/webp" => return Some(CachedImage::Resolved(Box::new(ImageKind::WEBP(data)))),
            "image/gif" => return Some(CachedImage::Resolved(Box::new(ImageKind::GIF(data)))),
            _ => {}
        }
    }

    let to_sniff = data.len().min(512); // sniff over svg design tools meta comments
    let scratch = String::from_utf8_lossy(&data[..to_sniff]).to_lowercase();

    if scratch.contains("<svg") {
        return Some(CachedImage::DeferredSvg(data));
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_svg() {
        let data = Arc::new(br#"<svg viewBox="0 0 24 24"></svg>"#.to_vec());
        let result = to_cached_image(data).unwrap();
        assert!(matches!(result, CachedImage::DeferredSvg(_)));
    }

    #[test]
    fn parses_svg_with_leading_commnents() {
        let data =
            Arc::new(br#"<!-- exported using decal --><svg viewBox="0 0 24 24"></svg>"#.to_vec());
        let result = to_cached_image(data).unwrap();
        assert!(matches!(result, CachedImage::DeferredSvg(_)));
    }

    #[test]
    fn detects_data_urls() {
        assert!(is_remote_image("https://github.com/zignis/decal/image.png"));
        assert!(is_remote_image("image.png"));
        assert!(!is_remote_image("data:image/png;base64,VBNM"));
        assert!(!is_remote_image(" DATA:image/svg+xml,<svg/>"));
    }

    #[test]
    fn fails_on_invalid_data() {
        let data = Arc::new(vec![0x00, 0x01, 0x02, 0x03]);
        let result = to_cached_image(data);
        assert!(result.is_none());
    }
}
