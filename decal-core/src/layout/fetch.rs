use crate::layout::engine::CachedImage;
#[cfg(target_arch = "wasm32")]
use js_sys::{
    ArrayBuffer,
    Uint8Array,
};
#[cfg(fetch_any)]
use log::warn;
#[cfg(native_fetch_async)]
use reqwest::Client;
use std::sync::Arc;
#[cfg(native_fetch)]
use std::sync::LazyLock;
#[cfg(native_fetch)]
use std::time::Duration;
#[cfg(fetch_sync)]
use std::{
    sync::atomic::{
        AtomicUsize,
        Ordering,
    },
    thread,
};
#[cfg(fetch_sync)]
use ureq::Agent;
use usvg::ImageKind;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen_futures::JsFuture;
#[cfg(target_arch = "wasm32")]
use web_sys::{
    Request,
    RequestInit,
    Response,
};

/// Reqwest client
#[cfg(native_fetch_async)]
static CLIENT: LazyLock<Client> = LazyLock::new(Client::new);

#[cfg(fetch_sync)]
static AGENT: LazyLock<Agent> = LazyLock::new(Agent::new_with_defaults);

/// The maximum number of images fetched concurrently.
#[cfg(fetch_sync)]
const MAX_FETCH_THREADS: usize = 4;

/// Returns `true` if the image referenced by `href` is on a remote server.
#[cfg(fetch_any)]
pub(crate) fn is_remote_image(href: &str) -> bool {
    !href
        .trim_start()
        .get(..5)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("data:"))
}

/// Fetches an image from a URL asynchronously (for WASM).
#[cfg(target_arch = "wasm32")]
pub(crate) async fn fetch_image_async(href: &str) -> Option<CachedImage> {
    warn_on_failure(href, try_fetch_image_async(href).await)
}

/// Fetches an image from the given URL asynchronously.
#[cfg(target_arch = "wasm32")]
async fn try_fetch_image_async(href: &str) -> Option<CachedImage> {
    let window = web_sys::window()?;

    let opts = RequestInit::new();
    opts.set_method("GET");
    let req = Request::new_with_str_and_init(href, &opts).ok()?;

    let res_value = JsFuture::from(window.fetch_with_request(&req)).await.ok()?;
    let res: Response = res_value.dyn_into().ok()?;

    if !res.ok() {
        return None;
    }

    let buf: ArrayBuffer = JsFuture::from(res.array_buffer().ok()?)
        .await
        .ok()?
        .dyn_into()
        .ok()?;

    to_cached_image(Arc::new(Uint8Array::new(&buf).to_vec()))
}

/// Fetches an image from a URL asynchronously (for bare-metal).
#[cfg(native_fetch_async)]
pub(crate) async fn fetch_image_async(
    href: &str,
    timeout: Option<Duration>,
) -> Option<CachedImage> {
    warn_on_failure(href, try_fetch_image_async(href, timeout).await)
}

/// Fetches an image from the given URL asynchronously.
#[cfg(native_fetch_async)]
async fn try_fetch_image_async(href: &str, timeout: Option<Duration>) -> Option<CachedImage> {
    let mut req = CLIENT.get(href);

    if let Some(timeout) = timeout {
        req = req.timeout(timeout);
    }

    let res = req.send().await.ok()?;

    if !res.status().is_success() {
        return None;
    }

    let buf = res.bytes().await.ok()?;
    to_cached_image(Arc::new(buf.to_vec()))
}

/// Fetches images from URLs concurrently on up to [`MAX_FETCH_THREADS`]
/// threads.
///
/// `timeout` applies to each request.
///
/// Returns the images that were fetched.
#[cfg(fetch_sync)]
pub(crate) fn fetch_images_sync(
    hrefs: &[&String],
    timeout: Option<Duration>,
) -> Vec<(String, CachedImage)> {
    let fetch = |href: &String| fetch_image_sync(href, timeout).map(|image| (href.clone(), image));
    let threads = hrefs.len().min(MAX_FETCH_THREADS);

    if threads <= 1 {
        return hrefs.iter().filter_map(|href| fetch(href)).collect();
    }

    let next = AtomicUsize::new(0);
    let worker = || {
        let mut images = Vec::new();

        while let Some(href) = hrefs.get(next.fetch_add(1, Ordering::Relaxed)) {
            images.extend(fetch(href));
        }

        images
    };

    thread::scope(|scope| {
        let workers = (0..threads)
            .map(|_| scope.spawn(worker))
            .collect::<Vec<_>>();

        workers
            .into_iter()
            .flat_map(|worker| worker.join().unwrap_or_default())
            .collect()
    })
}

/// Fetches an image from a URL synchronously.
#[cfg(fetch_sync)]
pub(crate) fn fetch_image_sync(href: &str, timeout: Option<Duration>) -> Option<CachedImage> {
    warn_on_failure(href, try_fetch_image_sync(href, timeout))
}

/// Fetches an image from the given URL.
#[cfg(fetch_sync)]
fn try_fetch_image_sync(href: &str, timeout: Option<Duration>) -> Option<CachedImage> {
    let mut res = AGENT
        .get(href)
        .config()
        .timeout_global(timeout)
        .build()
        .call()
        .ok()?;

    if !res.status().is_success() {
        return None;
    }

    let buf = res.body_mut().read_to_vec().ok()?;
    to_cached_image(Arc::new(buf))
}

/// Logs a warning if an image could not be loaded.
#[cfg(fetch_any)]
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
        let data = Arc::new(
            br#"<!-- exported using some tool --><svg viewBox="0 0 24 24"></svg>"#.to_vec(),
        );
        let result = to_cached_image(data).unwrap();
        assert!(matches!(result, CachedImage::DeferredSvg(_)));
    }

    #[test]
    #[cfg(feature = "fetch")]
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
