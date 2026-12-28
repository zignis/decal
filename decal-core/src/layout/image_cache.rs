use crate::layout::ImageOptions;
#[cfg(feature = "fetch-async")]
use crate::layout::fetch_image_async;
#[cfg(fetch_any)]
use crate::layout::{
    Scene,
    is_remote_image,
};
#[cfg(fetch_sync)]
use crate::layout::{
    fetch_image_sync,
    fetch_images_sync,
};
#[cfg(feature = "fetch-async")]
use futures::future::join_all;
use hashbrown::HashSet;
use lru::LruCache;
use parking_lot::Mutex;
use std::{
    num::NonZeroUsize,
    sync::Arc,
};
use usvg::{
    ImageKind,
    Resolvers,
    Tree,
};

/// Wrapper around the image data (to defer SVG parsing until rasterization).
#[derive(Clone)]
pub(crate) enum CachedImage {
    Resolved(Box<ImageKind>),
    #[cfg_attr(not(fetch_any), allow(dead_code))]
    DeferredSvg(Arc<Vec<u8>>),
}

impl CachedImage {
    fn into_image_kind(
        self,
        usvg_opts: &usvg::Options,
        resolvers: &usvg::Resolvers,
    ) -> Option<ImageKind> {
        match self {
            CachedImage::Resolved(kind) => Some(*kind),
            // external images inside an SVG image are ignored
            CachedImage::DeferredSvg(data) => Tree::from_data_nested(&data, usvg_opts, resolvers)
                .ok()
                .map(ImageKind::SVG),
        }
    }
}

/// Shared image cache type used to deduplicate decoded raster images across
/// renders.
#[derive(Debug, Clone)]
pub(crate) struct ImageCache(pub(super) Arc<Mutex<LruCache<String, CachedImage>>>);

impl ImageCache {
    /// Creates a cache that holds up to `capacity` images.
    pub(crate) fn new(capacity: NonZeroUsize) -> Self {
        Self(Arc::new(Mutex::new(LruCache::new(capacity))))
    }

    pub(crate) fn clear(&self) {
        self.0.lock().clear();
    }

    /// Resolves and caches external images referenced by `href`.
    ///
    /// - `failed` holds the `href`s of images that failed to load while
    ///   preloading
    /// - `resolvers` load images nested in SVG images.
    ///
    /// Returns `None` if the image cannot be loaded.
    ///
    /// [`Options`]: usvg::Options
    pub(crate) fn resolve(
        &self,
        failed: &HashSet<String>,
        href: &str,
        opts: &ImageOptions,
        usvg_opts: &usvg::Options,
        resolvers: &Resolvers,
    ) -> Option<ImageKind> {
        // unlocks the cache while the image is parsed
        let cached = self.0.lock().get(href).cloned();
        if let Some(image) = cached {
            return image.into_image_kind(usvg_opts, resolvers);
        }

        // skip images that already failed in this render
        if failed.contains(href) {
            return None;
        }

        let image = if let Some(resolve) = &opts.href_string_resolver {
            resolve(href, usvg_opts).map(|img| CachedImage::Resolved(Box::new(img)))
        } else {
            // blocking fetch
            #[cfg(fetch_sync)]
            {
                fetch_image_sync(href, opts.fetch_timeout)
            }

            // this will only be called when the `fetch` feature is disabled and the user
            // hasn't provided a href resolver; image will already be resolved and preloaded
            // into the cache when using the `fetch-async` feature
            #[cfg(not(fetch_sync))]
            {
                log::warn!(
                    "failed to get image `{href}`: `fetch` feature is not available and image resolver is not provided",
                );

                None
            }
        };

        if let Some(kind) = image.clone() {
            self.0.lock().push(href.to_string(), kind);
        }

        image.and_then(|img| img.into_image_kind(usvg_opts, resolvers))
    }

    /// Preloads all external images refs in the scene into the cache
    /// synchronously.
    ///
    /// Used on bare-metal with `fetch` feature. Returns the `href`s of images
    /// that failed to load.
    #[cfg(fetch_sync)]
    pub(crate) fn preload(&self, scene: &Scene, opts: &ImageOptions) -> HashSet<String> {
        let uncached = self.uncached(scene, opts);
        let fetched = fetch_images_sync(&uncached, opts.fetch_timeout);
        self.insert_fetched(&uncached, fetched)
    }

    /// Preloads all external images refs in the scene into the cache
    /// asynchronously.
    ///
    /// Used on WASM targets and on bare-metal with `fetch-async` feature.
    /// Returns the `href`s of images that failed to load.
    #[cfg(feature = "fetch-async")]
    pub(crate) async fn preload_async(
        &self,
        scene: &Scene,
        opts: &ImageOptions<'_>,
    ) -> HashSet<String> {
        let uncached = self.uncached(scene, opts);
        let fetches = uncached.iter().map(|&href| async move {
            let image = fetch_image_async(href, opts).await?;
            Some((href.clone(), image))
        });
        let fetched = join_all(fetches).await.into_iter().flatten().collect();

        self.insert_fetched(&uncached, fetched)
    }

    /// Returns the remote images of the scene that must be fetched.
    ///
    /// # Note
    /// Grows the cache so it can hold every image of the scene.
    #[cfg(fetch_any)]
    fn uncached<'a>(&self, scene: &'a Scene, opts: &ImageOptions<'_>) -> Vec<&'a String> {
        // resolver loads images itself
        if opts.href_string_resolver.is_some() {
            return Vec::new();
        }

        let refs = scene.image_refs();
        let mut cache = self.0.lock();

        if let Some(cap) = NonZeroUsize::new(refs.len())
            && cap > cache.cap()
        {
            cache.resize(cap);
        }

        // `cache.get` promotes the images to the MRU pos; so they aren't evicted when
        // fetching new images
        refs.iter()
            .filter(|href| is_remote_image(href))
            .filter(|href| must_refetch(href, opts) || cache.get(*href).is_none())
            .collect()
    }

    /// Caches the fetched images and returns the `href`s that failed to load.
    #[cfg(fetch_any)]
    fn insert_fetched(
        &self,
        requested: &[&String],
        fetched: Vec<(String, CachedImage)>,
    ) -> HashSet<String> {
        let mut failed = requested
            .iter()
            .map(|&href| href.clone())
            .collect::<HashSet<_>>();
        let mut cache = self.0.lock();

        for (href, image) in fetched {
            failed.remove(&href);
            cache.push(href, image);
        }

        failed
    }

    /// Cleans up the image cache post rasterization.
    pub(crate) fn cleanup(&self, opts: &ImageOptions<'_>) {
        if opts.disable_caching {
            self.0.lock().clear();
            return;
        }

        let mut cache = self.0.lock();

        for href in &opts.cache_ignore_list {
            cache.pop(href);
        }

        if let Some(ignore_fn) = &opts.cache_ignore_fn {
            let stale = cache
                .iter()
                .map(|(key, _)| key.clone())
                .filter(|key| ignore_fn(key))
                .collect::<Vec<_>>();

            for image in stale {
                cache.pop(&image);
            }
        }
    }
}

/// Returns `true` if the image referenced by `href` must be freshly
/// fetched.
#[cfg(fetch_any)]
fn must_refetch(href: &str, opts: &ImageOptions<'_>) -> bool {
    opts.disable_caching
        || opts.cache_ignore_list.iter().any(|item| item == href)
        || opts.cache_ignore_fn.as_ref().is_some_and(|f| f(href))
}
