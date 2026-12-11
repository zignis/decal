#[cfg(any(target_arch = "wasm32", feature = "fetch-async"))]
use crate::layout::fetch_image_async;
#[cfg(all(not(target_arch = "wasm32"), feature = "fetch"))]
use crate::layout::fetch_images_sync;
#[cfg(any(target_arch = "wasm32", feature = "fetch", feature = "fetch-async"))]
use crate::layout::is_remote_image;
use crate::{
    layout::{
        ImageOptions,
        RasterizeError,
        RasterizeOptions,
        Scene,
        VectorizeError,
        VectorizeOptions,
        font::FontRegistry,
    },
    primitives::Size,
};
#[cfg(any(target_arch = "wasm32", feature = "fetch-async"))]
use futures::future::join_all;
use hashbrown::HashSet;
use lru::LruCache;
use parking_lot::Mutex;
use smart_default::SmartDefault;
use std::{
    fmt::Write,
    num::NonZeroUsize,
    sync::Arc,
};
use tiny_skia::Pixmap;
use usvg::{
    ImageKind,
    Tree,
};

/// Wrapper around the image data (to defer SVG parsing until rasterization).
#[derive(Clone)]
pub(crate) enum CachedImage {
    Resolved(Box<ImageKind>),
    #[cfg_attr(
        not(any(target_arch = "wasm32", feature = "fetch", feature = "fetch-async")),
        allow(dead_code)
    )]
    DeferredSvg(Arc<Vec<u8>>),
}

impl CachedImage {
    pub(crate) fn into_image_kind(self, usvg_opts: &usvg::Options) -> Option<ImageKind> {
        match self {
            CachedImage::Resolved(kind) => Some(*kind),
            CachedImage::DeferredSvg(data) => {
                Tree::from_data(&data, usvg_opts).ok().map(ImageKind::SVG)
            }
        }
    }
}

/// Shared image cache type used to deduplicate decoded raster images across
/// renders.
pub(crate) type ImageCache = Arc<Mutex<LruCache<String, CachedImage>>>;

/// Default capacity used for the image cache.
const DEFAULT_IMAGE_CACHE_CAP: NonZeroUsize = NonZeroUsize::new(128).expect("128 is non-zero");

/// Configuration options controlling engine-wide behavior.
#[derive(Debug, SmartDefault)]
#[non_exhaustive]
pub struct EngineOptions {
    /// Font registry used for text layout and rendering (empty by default).
    pub fonts: FontRegistry,
    /// Maximum number of images retained in the image cache.
    #[default(DEFAULT_IMAGE_CACHE_CAP)]
    pub image_cache_capacity: NonZeroUsize,
}

impl EngineOptions {
    /// Sets [`EngineOptions::fonts`].
    pub fn fonts(mut self, value: FontRegistry) -> Self {
        self.fonts = value;
        self
    }

    /// Sets [`EngineOptions::image_cache_capacity`].
    pub fn image_cache_capacity(mut self, value: NonZeroUsize) -> Self {
        self.image_cache_capacity = value;
        self
    }
}

/// The rendering engine responsible for preparing scenes and performing
/// vectorization or rasterization.
///
/// # Parallel rendering
///
/// This engine renders one scene at a time. To render on multiple threads,
/// clone this engine on each thread. Each clone has its own copy of the fonts
/// (and font cache) and share the image cache with the engine it was cloned
/// from. Fonts appended to a clone are not added to the other engines.
///
/// ```rust,no_run
/// use decal::prelude::*;
/// use std::thread;
///
/// let fonts = FontRegistry::new().load_system_fonts();
/// let engine = Engine::new(EngineOptions::default().fonts(fonts));
///
/// thread::scope(|scope| {
///     for title in ["alice", "bob", "tom"] {
///         let mut engine = engine.clone();
///         scope.spawn(move || {
///             let mut scene = decal! {
///                 Text(title)
///             };
///             engine.vectorize(&mut scene, &VectorizeOptions::default())
///         });
///     }
/// });
/// ```
#[derive(Debug)]
pub struct Engine {
    /// Shared font registry.
    fonts: Arc<Mutex<FontRegistry>>,
    /// Global image cache.
    image_cache: ImageCache,
}

impl Clone for Engine {
    fn clone(&self) -> Self {
        Self {
            fonts: Arc::new(Mutex::new(self.fonts.lock().clone())),
            image_cache: self.image_cache.clone(),
        }
    }
}

impl Engine {
    /// Creates a new rendering [`Engine`] with the provided options.
    ///
    /// # Arguments
    /// - `options`: The [`EngineOptions`] used to initialize the engine.
    ///
    /// # Returns
    /// - [`Self`]
    pub fn new(options: EngineOptions) -> Self {
        Self {
            fonts: Arc::new(Mutex::new(options.fonts)),
            image_cache: Arc::new(Mutex::new(LruCache::new(options.image_cache_capacity))),
        }
    }

    /// Registers a font in the font registry.
    ///
    /// The font becomes available to all subsequent layout and render
    /// operations.
    ///
    /// # Arguments
    /// - `alias`: The font family name used to reference the font.
    /// - `data`: The raw font data.
    pub fn append_font<T>(&mut self, alias: &str, data: T)
    where
        T: Into<Vec<u8>>,
    {
        self.fonts.lock().append_font(alias, data);
    }

    /// Rasterizes the given scene into a [`Pixmap`].
    ///
    /// # Note for WASM usage
    /// On WASM targets, this synchronous method cannot perform network
    /// requests. If your scene references external images, they will fail to
    #[cfg_attr(
        any(target_arch = "wasm32", feature = "fetch-async"),
        doc = " load. You must use [`rasterize_async`](Engine::rasterize_async) instead, or"
    )]
    #[cfg_attr(
        not(any(target_arch = "wasm32", feature = "fetch-async")),
        doc = " load. You must use `rasterize_async` instead, or"
    )]
    /// provide a custom `href_string_resolver` in [`ImageOptions`].
    ///
    /// # Arguments
    /// - `scene`: The scene to rasterize.
    /// - `options`: The [`RasterizeOptions`] value.
    ///
    /// # Returns
    /// - On success, a tuple containing:
    ///     - [`Pixmap`]: Scaled pixmap containing the image data.
    ///     - [`Size<f32>`]: Scene size before scaling.
    /// - [`RasterizeError`] on failure.
    pub fn rasterize(
        &mut self,
        scene: &mut Scene,
        options: &RasterizeOptions,
    ) -> Result<(Pixmap, Size<f32>), RasterizeError> {
        #[cfg(all(not(target_arch = "wasm32"), feature = "fetch"))]
        let failed = self.preload_images(scene, &options.image);
        #[cfg(not(all(not(target_arch = "wasm32"), feature = "fetch")))]
        let failed = HashSet::new();
        let output = self
            .prepare(scene)
            .rasterize(&self.image_cache, &failed, options);
        self.cleanup_cache(&options.image);
        output
    }

    /// Rasterizes the given scene into a [`Pixmap`] asynchronously.
    ///
    /// The primary advantage of this method over [`rasterize`] is that it
    /// asynchronously preloads all external images present in the scene before
    /// rendering the scene.
    ///
    /// # Arguments
    /// - `scene`: The scene to rasterize.
    /// - `options`: The [`RasterizeOptions`] value.
    ///
    /// # Returns
    /// - On success, a tuple containing:
    ///     - [`Pixmap`]: Scaled pixmap containing the image data.
    ///     - [`Size<f32>`]: Scene size before scaling.
    /// - [`RasterizeError`] on failure.
    ///
    /// [`rasterize`]: Engine::rasterize
    #[cfg(any(target_arch = "wasm32", feature = "fetch-async"))]
    pub async fn rasterize_async(
        &mut self,
        scene: &mut Scene,
        options: &RasterizeOptions<'_>,
    ) -> Result<(Pixmap, Size<f32>), RasterizeError> {
        let failed = self.preload_images_async(scene, &options.image).await;
        let output = self
            .prepare(scene)
            .rasterize(&self.image_cache, &failed, options);
        self.cleanup_cache(&options.image);
        output
    }

    /// Vectorizes the given scene into an SVG string.
    ///
    /// # Arguments
    /// - `scene`: The scene to vectorize.
    /// - `options`: The [`VectorizeOptions`] value.
    ///
    /// # Returns
    /// - On success, a tuple containing:
    ///     - [`String`]: The SVG string.
    ///     - [`Size<f32>`]: Scene size before scaling.
    /// - [`VectorizeError`] on failure.
    pub fn vectorize(
        &mut self,
        scene: &mut Scene,
        options: &VectorizeOptions,
    ) -> Result<(String, Size<f32>), VectorizeError> {
        self.prepare(scene).vectorize(options)
    }

    /// Streams the vectorized SVG representation of the scene to the provided
    /// destination.
    ///
    /// # Arguments
    /// - `destination`: The output writer.
    /// - `scene`: The scene to vectorize.
    /// - `options`: The [`VectorizeOptions`] value.
    ///
    /// # Returns
    /// - Scene size on success.
    /// - [`VectorizeError`] on failure.
    pub fn stream_vector<T>(
        &mut self,
        destination: &mut T,
        scene: &mut Scene,
        options: &VectorizeOptions,
    ) -> Result<Size<f32>, VectorizeError>
    where
        T: Write,
    {
        self.prepare(scene).stream_vector(destination, options)
    }

    /// Preloads all external images refs in the scene into the cache
    /// synchronously.
    ///
    /// Used on bare-metal with `fetch` feature.
    ///
    /// # Returns
    /// - The `href`s of images that failed to load.
    #[cfg(all(not(target_arch = "wasm32"), feature = "fetch"))]
    fn preload_images(&self, scene: &Scene, opts: &ImageOptions) -> HashSet<String> {
        // the resolver loads images itself
        if opts.href_string_resolver.is_some() {
            return HashSet::new();
        }

        let refs = scene.image_refs();

        let uncached = {
            let mut cache = self.image_cache.lock();
            let mut uncached = Vec::new();

            if let Some(cap) = NonZeroUsize::new(refs.len())
                && cap > cache.cap()
            {
                cache.resize(cap);
            }

            for href in refs.iter().filter(|href| is_remote_image(href)) {
                // use cache.get here to promote required images to MRU positions so they aren't
                // accidentally evicted when fetching new images
                if Self::must_refetch_image(href, opts) || cache.get(href).is_none() {
                    uncached.push(href);
                }
            }

            uncached
        };

        let fetched = fetch_images_sync(&uncached, opts.fetch_timeout);
        let mut failed = uncached.into_iter().cloned().collect::<HashSet<_>>();
        let mut cache = self.image_cache.lock();

        for (href, image) in fetched {
            failed.remove(&href);
            cache.push(href, image);
        }

        failed
    }

    /// Preloads all external images refs in the scene into the cache
    /// asynchronously.
    ///
    /// Used on WASM targets and on bare-metal with `fetch-async` feature.
    ///
    /// # Returns
    /// - The `href`s of images that failed to load.
    #[cfg(any(target_arch = "wasm32", feature = "fetch-async"))]
    async fn preload_images_async(
        &self,
        scene: &Scene,
        opts: &ImageOptions<'_>,
    ) -> HashSet<String> {
        // the resolver loads images itself
        if opts.href_string_resolver.is_some() {
            return HashSet::new();
        }

        let refs = scene.image_refs();

        let uncached = {
            let mut cache = self.image_cache.lock();
            let mut uncached = Vec::new();

            if let Some(cap) = NonZeroUsize::new(refs.len())
                && cap > cache.cap()
            {
                cache.resize(cap);
            }

            for href in refs.iter().filter(|href| is_remote_image(href)) {
                // use cache.get here to promote required images to MRU positions so they aren't
                // accidentally evicted when fetching new images
                if Self::must_refetch_image(href, opts) || cache.get(href).is_none() {
                    uncached.push(href);
                }
            }

            uncached
        };

        #[cfg(not(target_arch = "wasm32"))]
        let timeout = opts.fetch_timeout;
        let futures = uncached
            .into_iter()
            .map(|href| {
                let href = href.clone();

                async move {
                    #[cfg(not(target_arch = "wasm32"))]
                    let image = fetch_image_async(&href, timeout).await;
                    #[cfg(target_arch = "wasm32")]
                    let image = fetch_image_async(&href).await;
                    (href, image)
                }
            })
            .collect::<Vec<_>>();

        let images = join_all(futures).await;
        let mut failed = HashSet::new();
        let mut cache = self.image_cache.lock();

        for (href, image) in images {
            match image {
                Some(kind) => {
                    cache.push(href, kind);
                }
                None => {
                    failed.insert(href);
                }
            }
        }

        failed
    }

    /// Returns `true` if the image referenced by `href` must be freshly
    /// fetched.
    #[cfg(any(target_arch = "wasm32", feature = "fetch", feature = "fetch-async"))]
    fn must_refetch_image(href: &str, opts: &ImageOptions<'_>) -> bool {
        opts.disable_caching
            || opts.cache_ignore_list.iter().any(|item| item == href)
            || opts.cache_ignore_fn.as_ref().is_some_and(|f| f(href))
    }

    /// Cleans up the image cache post rasterization.
    fn cleanup_cache(&self, opts: &ImageOptions<'_>) {
        if opts.disable_caching {
            self.image_cache.lock().clear();
            return;
        }

        let mut cache = self.image_cache.lock();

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

    /// Prepares the scene for rendering.
    ///
    /// This injects the engine font registry and computes layout.
    fn prepare<'a>(&self, scene: &'a mut Scene) -> &'a mut Scene {
        scene.set_fonts(self.fonts.clone());
        scene.compute_layout();
        scene
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        builders::Block,
        capabilities::{
            Background,
            Dimensions,
            FilterEffects,
        },
        filters::Filter,
        primitives::Color,
    };
    #[cfg(not(target_arch = "wasm32"))]
    use crate::{
        builders::{
            Column,
            Text,
        },
        capabilities::{
            Drawable,
            Textual,
        },
        primitives::FontWeight,
    };

    #[test]
    fn can_be_sent_between_threads() {
        fn assert_send_sync<T>()
        where
            T: Send + Sync,
        {
        }

        assert_send_sync::<Engine>();
        assert_send_sync::<FontRegistry>();
    }

    #[test]
    fn clones_have_local_fonts_and_shared_images() {
        let engine = Engine::new(EngineOptions::default());
        let mut clone = engine.clone();
        clone.append_font(
            "code",
            include_bytes!("../../tests/fixtures/Inconsolata.ttf"),
        );

        assert!(!Arc::ptr_eq(&engine.fonts, &clone.fonts));
        assert!(engine.fonts.lock().system.db().is_empty());
        assert!(Arc::ptr_eq(&engine.image_cache, &clone.image_cache));
    }

    #[test]
    fn sizes_shadow_filter_region_to_node() {
        let mut engine = Engine::new(EngineOptions::default());
        let mut scene = Scene::new(
            Block::new()
                .size((100, 50))
                .background(Color::rgb(255, 255, 255))
                .fx(Filter::drop_shadow(0.0, 4.0, 8.0, Color::rgb(0, 0, 0)))
                .finish(),
        );

        let (svg, _) = engine
            .vectorize(&mut scene, &VectorizeOptions::default())
            .unwrap();

        assert_eq!(svg.matches("<filter").count(), 1);
        assert!(svg.contains(r#"<filter x="-24" y="-20" width="148" height="98" id=""#));
        assert!(svg.contains(r#"filterUnits="userSpaceOnUse""#));
        let iri = svg
            .split(r#"filter="url(#"#)
            .nth(1)
            .unwrap()
            .split(')')
            .next()
            .unwrap();
        assert!(svg.contains(&format!(r#"id="{iri}""#)));
    }

    #[test]
    fn scales_raster_image() {
        let mut engine = Engine::new(EngineOptions::default());
        let mut scene = Scene::new(
            Block::new()
                .size((10, 6))
                .background(Color::rgb(255, 0, 0))
                .finish(),
        );

        let (pixmap, size) = engine
            .rasterize(&mut scene, &RasterizeOptions::default())
            .unwrap();
        assert_eq!((pixmap.width(), pixmap.height()), (10, 6));
        assert_eq!((size.width(), size.height()), (10.0, 6.0));

        let (pixmap, size) = engine
            .rasterize(&mut scene, &RasterizeOptions::default().scale(2.0))
            .unwrap();
        assert_eq!((pixmap.width(), pixmap.height()), (20, 12));
        assert_eq!((size.width(), size.height()), (10.0, 6.0));

        // drawing should be scaled too
        let corner = pixmap.pixel(19, 11).unwrap();
        assert_eq!(corner.red(), 255);
        assert_eq!(corner.alpha(), 255);
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn vectorize_texts(fonts: FontRegistry, texts: Vec<Text>) -> String {
        let mut scene = Scene::new(Column::new().finish());

        for text in texts {
            scene.append_child(scene.root_id(), text.finish());
        }

        Engine::new(EngineOptions::default().fonts(fonts))
            .vectorize(&mut scene, &VectorizeOptions::default())
            .unwrap()
            .0
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn renders_loaded_fonts_with_system_fonts() {
        let fonts = || {
            FontRegistry::new()
                .load_font(
                    "Texturina",
                    include_bytes!("../../tests/fixtures/Texturina.ttf"),
                )
                .load_font(
                    "Noto Sans JP",
                    include_bytes!("../../tests/fixtures/NotoSansJP.ttf"),
                )
                .default_family("Texturina")
        };

        let texts = || {
            vec![
                Text::new("abc"),
                Text::new("lmn").font_weight(FontWeight::Bold),
                Text::new("xyz").font_weight(FontWeight::Value(450)),
                Text::new("ピザ").font_family("Noto Sans JP"),
            ]
        };

        assert_eq!(
            vectorize_texts(fonts().load_system_fonts(), texts()),
            vectorize_texts(fonts(), texts())
        );
    }

    #[cfg(all(not(target_arch = "wasm32"), feature = "fetch"))]
    mod fetch {
        use super::*;
        use crate::{
            builders::{
                Image,
                Row,
            },
            capabilities::Drawable,
        };
        use std::{
            io::{
                Read,
                Write as _,
            },
            net::TcpListener,
            sync::atomic::{
                AtomicUsize,
                Ordering,
            },
            thread,
            time::{
                Duration,
                Instant,
            },
        };

        const DELAY: Duration = Duration::from_millis(300);
        const IMAGE: &[u8] = include_bytes!("../../tests/fixtures/4_dice.png");

        /// Serves [`IMAGE`] on a local port after [`DELAY`].
        ///
        /// # Returns
        /// - The server URL and the number of requests served.
        fn serve() -> (String, Arc<AtomicUsize>) {
            serve_with(true)
        }

        /// Serves [`IMAGE`] / `404` response if `found` is `false`; on a local
        /// port after [`DELAY`].
        ///
        /// # Returns
        /// - The server URL and the number of requests served.
        fn serve_with(found: bool) -> (String, Arc<AtomicUsize>) {
            let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            let url = format!("http://{}", listener.local_addr().unwrap());
            let requests = Arc::new(AtomicUsize::new(0));
            let counter = requests.clone();

            thread::spawn(move || {
                for mut stream in listener.incoming().flatten() {
                    let counter = counter.clone();

                    thread::spawn(move || {
                        let mut request = Vec::new();
                        let mut buf = [0; 1024];

                        while !request.ends_with(b"\r\n\r\n") {
                            match stream.read(&mut buf) {
                                Ok(0) | Err(_) => return,
                                Ok(len) => request.extend_from_slice(&buf[..len]),
                            }
                        }

                        counter.fetch_add(1, Ordering::SeqCst);
                        thread::sleep(DELAY);

                        if !found {
                            let _ = write!(
                                stream,
                                "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n"
                            );
                            return;
                        }

                        let _ = write!(
                            stream,
                            "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\n\r\n",
                            IMAGE.len()
                        );
                        let _ = stream.write_all(IMAGE);
                    });
                }
            });

            (url, requests)
        }

        /// Creates a scene with `count` images from `url`.
        fn scene(url: &str, count: usize) -> Scene {
            let mut scene = Scene::new(Row::new().finish());

            for i in 0..count {
                let image = Image::new(format!("{url}/{i}.png"), 8.0, 8.0);
                scene.append_child(scene.root_id(), image.finish());
            }

            scene
        }

        #[test]
        fn fetches_images_concurrently() {
            let (url, requests) = serve();
            let mut scene = scene(&url, 6);
            let mut engine = Engine::new(EngineOptions::default());
            engine
                .rasterize(&mut scene, &RasterizeOptions::default())
                .unwrap();

            assert_eq!(requests.load(Ordering::SeqCst), 6);
            assert_eq!(engine.image_cache.lock().len(), 6);
        }

        #[test]
        fn reuses_cached_images() {
            let (url, requests) = serve();
            let mut scene = scene(&url, 3);
            let mut engine = Engine::new(EngineOptions::default());
            let options = RasterizeOptions::default();

            engine.rasterize(&mut scene, &options).unwrap();
            engine.rasterize(&mut scene, &options).unwrap();

            assert_eq!(requests.load(Ordering::SeqCst), 3);
        }

        #[test]
        fn skips_timed_out_images() {
            let (url, _) = serve();
            let mut scene = scene(&url, 1);
            let mut engine = Engine::new(EngineOptions::default());
            let options = RasterizeOptions {
                image: ImageOptions {
                    fetch_timeout: Some(DELAY / 4),
                    ..Default::default()
                },
                ..Default::default()
            };

            let start = Instant::now();
            engine.rasterize(&mut scene, &options).unwrap();

            assert!(start.elapsed() < DELAY, "fetched for {:?}", start.elapsed());
            assert_eq!(engine.image_cache.lock().len(), 0);
        }

        #[test]
        fn loads_failed_images_once_per_render() {
            let (url, requests) = serve_with(false);
            let mut scene = scene(&url, 2);
            let mut engine = Engine::new(EngineOptions::default());
            let options = RasterizeOptions::default();

            engine.rasterize(&mut scene, &options).unwrap();
            assert_eq!(requests.load(Ordering::SeqCst), 2);

            // failed images are retried on the next render
            engine.rasterize(&mut scene, &options).unwrap();
            assert_eq!(requests.load(Ordering::SeqCst), 4);
            assert_eq!(engine.image_cache.lock().len(), 0);
        }

        #[test]
        fn uses_custom_href_resolver() {
            let (url, requests) = serve();
            let mut scene = scene(&url, 2);
            let mut engine = Engine::new(EngineOptions::default());
            let resolved = Arc::new(AtomicUsize::new(0));
            let counter = resolved.clone();
            let options = RasterizeOptions::default().image(
                ImageOptions::default().href_string_resolver(move |_, _| {
                    counter.fetch_add(1, Ordering::SeqCst);
                    Some(ImageKind::PNG(Arc::new(IMAGE.to_vec())))
                }),
            );

            engine.rasterize(&mut scene, &options).unwrap();

            assert_eq!(resolved.load(Ordering::SeqCst), 2);
            assert_eq!(requests.load(Ordering::SeqCst), 0);
        }

        #[test]
        fn skips_fetching_data_uri() {
            let mut scene = Scene::new(Row::new().finish());
            let image = Image::new("data:image/png;base64,VBNM", 8.0, 8.0);
            scene.append_child(scene.root_id(), image.finish());

            let mut engine = Engine::new(EngineOptions::default());
            engine
                .rasterize(&mut scene, &RasterizeOptions::default())
                .unwrap();

            assert_eq!(engine.image_cache.lock().len(), 0);
        }
    }
}
