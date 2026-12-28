use super::{
    to_cached_image,
    warn_on_failure,
};
use crate::layout::CachedImage;
use std::{
    sync::{
        Arc,
        LazyLock,
        atomic::{
            AtomicUsize,
            Ordering,
        },
    },
    thread,
    time::Duration,
};
use ureq::Agent;

static AGENT: LazyLock<Agent> = LazyLock::new(Agent::new_with_defaults);

/// The maximum number of images fetched concurrently.
const MAX_FETCH_THREADS: usize = 4;

/// Fetches images from URLs concurrently on up to [`MAX_FETCH_THREADS`]
/// threads.
///
/// `timeout` applies to each request.
///
/// Returns the images that were fetched.
pub(crate) fn fetch_images_sync(
    hrefs: &[&String],
    timeout: Option<Duration>,
) -> Vec<(String, CachedImage)> {
    let fetch = |href: &String| {
        let image = fetch_image_sync(href, timeout)?;
        Some((href.clone(), image))
    };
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
pub(crate) fn fetch_image_sync(href: &str, timeout: Option<Duration>) -> Option<CachedImage> {
    warn_on_failure(href, try_fetch_image_sync(href, timeout))
}

/// Fetches an image from the given URL.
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
