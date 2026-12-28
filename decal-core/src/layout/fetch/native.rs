use super::{
    to_cached_image,
    warn_on_failure,
};
use crate::layout::{
    CachedImage,
    ImageOptions,
};
use reqwest::Client;
use std::{
    sync::{
        Arc,
        LazyLock,
    },
    time::Duration,
};

/// Reqwest client
static CLIENT: LazyLock<Option<Client>> = LazyLock::new(|| {
    Client::builder()
        // connections only work while the runtime that opened them is running
        .pool_max_idle_per_host(0)
        .build()
        .ok()
});

/// Fetches an image from a URL asynchronously (for bare-metal).
pub(crate) async fn fetch_image_async(href: &str, opts: &ImageOptions<'_>) -> Option<CachedImage> {
    let image = try_fetch_image_async(href, opts.fetch_timeout).await;
    warn_on_failure(href, image)
}

/// Fetches an image from the given URL asynchronously.
async fn try_fetch_image_async(href: &str, timeout: Option<Duration>) -> Option<CachedImage> {
    let mut req = CLIENT.as_ref()?.get(href);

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
