#[cfg(fetch_async)]
use crate::layout::fetch_image_async;
#[cfg(fetch_sync)]
use crate::layout::fetch_images_sync;
#[cfg(fetch_any)]
use crate::layout::is_remote_image;
use crate::{
    error::{
        RasterizeError,
        VectorizeError,
    },
    layout::{
        ImageOptions,
        LaidOutScene,
        RasterizeOptions,
        Scene,
        VectorizeOptions,
        font::FontRegistry,
    },
    primitives::Size,
};
#[cfg(fetch_async)]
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
    #[cfg_attr(not(fetch_any), allow(dead_code))]
    DeferredSvg(Arc<Vec<u8>>),
}

impl CachedImage {
    pub(crate) fn into_image_kind(
        self,
        usvg_opts: &usvg::Options,
        resolvers: &usvg::Resolvers,
    ) -> Option<ImageKind> {
        match self {
            CachedImage::Resolved(kind) => Some(*kind),
            CachedImage::DeferredSvg(data) => Tree::from_data(&data, usvg_opts, resolvers)
                .ok()
                .map(ImageKind::SVG),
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
/// # Caching
/// The engine retains the shaped text and images used by recent renders.
///
/// # Parallel rendering
/// This engine renders one scene at a time. To render on multiple threads,
/// clone this engine on each thread. Each clone has its own copy of the fonts
/// (and font cache) and shares the image cache with the engine it was cloned
/// from. Fonts appended to a clone are not added to the other engines.
///
/// Scenes are stateless and can be shared between threads to be rendered by
/// multiple engines.
///
/// ```rust,no_run
/// use decal::prelude::*;
/// use std::thread;
///
/// let fonts = FontRegistry::new().load_system_fonts();
/// let engine = Engine::new(EngineOptions::default().fonts(fonts));
/// let scene = decal! {
///     Text("hello")
/// };
///
/// thread::scope(|scope| {
///     for scale in [1.0, 2.0, 3.0] {
///         let mut engine = engine.clone();
///         let scene = &scene;
///         scope.spawn(move || engine.rasterize(scene, &RasterizeOptions::default().scale(scale)));
///     }
/// });
/// ```
#[derive(Debug, Clone)]
pub struct Engine {
    fonts: FontRegistry,
    /// Image cache (shared with the clones of the engine).
    image_cache: ImageCache,
}

impl Engine {
    /// Creates a new rendering [`Engine`] with the provided options.
    pub fn new(options: EngineOptions) -> Self {
        Self {
            fonts: options.fonts,
            image_cache: Arc::new(Mutex::new(LruCache::new(options.image_cache_capacity))),
        }
    }

    /// Registers a font in the font registry.
    ///
    /// The font becomes available to all subsequent layout and render
    /// operations.
    pub fn append_font<T>(&mut self, alias: &str, data: T)
    where
        T: Into<Vec<u8>>,
    {
        self.fonts.append_font(alias, data);
    }

    /// Drops the cached text and images. The image cache is shared with the
    /// clones of this engine.
    pub fn clear_caches(&mut self) {
        self.fonts.clear_caches();
        self.image_cache.lock().clear();
    }

    /// Rasterizes the given scene into a [`Pixmap`].
    ///
    /// # Note for WASM usage
    /// On WASM targets, this synchronous method cannot perform network
    /// requests. If your scene references external images, they will fail to
    #[cfg_attr(
        fetch_async,
        doc = " load. You must use [`rasterize_async`](Engine::rasterize_async) instead, or"
    )]
    #[cfg_attr(
        not(fetch_async),
        doc = " load. You must use `rasterize_async` instead, or"
    )]
    /// provide a custom `href_string_resolver` in [`ImageOptions`].
    ///
    /// Returns the pixmap and the size of the scene before scaling.
    pub fn rasterize(
        &mut self,
        scene: &Scene,
        options: &RasterizeOptions,
    ) -> Result<(Pixmap, Size<f32>), RasterizeError> {
        #[cfg(fetch_sync)]
        let failed = self.preload_images(scene, &options.image);
        #[cfg(not(fetch_sync))]
        let failed = HashSet::new();
        let output = self.render(scene, |scene, fonts, image_cache| {
            scene.rasterize(fonts, image_cache, &failed, options)
        });
        self.cleanup_cache(&options.image);
        output
    }

    /// Rasterizes the given scene into a [`Pixmap`] asynchronously.
    ///
    /// The primary advantage of this method over [`rasterize`] is that it
    /// asynchronously preloads all external images present in the scene before
    /// rendering the scene.
    ///
    /// Returns the pixmap and the size of the scene before scaling.
    ///
    /// [`rasterize`]: Engine::rasterize
    #[cfg(fetch_async)]
    pub async fn rasterize_async(
        &mut self,
        scene: &Scene,
        options: &RasterizeOptions<'_>,
    ) -> Result<(Pixmap, Size<f32>), RasterizeError> {
        let failed = self.preload_images_async(scene, &options.image).await;
        let output = self.render(scene, |scene, fonts, image_cache| {
            scene.rasterize(fonts, image_cache, &failed, options)
        });
        self.cleanup_cache(&options.image);
        output
    }

    /// Vectorizes the given scene into an SVG string.
    ///
    /// Returns the SVG and the size of the scene.
    pub fn vectorize(
        &mut self,
        scene: &Scene,
        options: &VectorizeOptions,
    ) -> Result<(String, Size<f32>), VectorizeError> {
        self.render(scene, |scene, fonts, _| scene.vectorize(fonts, options))
    }

    /// Streams the vectorized SVG representation of the scene to the provided
    /// destination.
    ///
    /// Returns the size of the scene.
    pub fn stream_vector<T>(
        &mut self,
        destination: &mut T,
        scene: &Scene,
        options: &VectorizeOptions,
    ) -> Result<Size<f32>, VectorizeError>
    where
        T: Write,
    {
        self.render(scene, |scene, fonts, _| {
            scene.stream_vector(destination, fonts, options)
        })
    }

    /// Preloads all external images refs in the scene into the cache
    /// synchronously.
    ///
    /// Used on bare-metal with `fetch` feature. Returns the `href`s of images
    /// that failed to load.
    #[cfg(fetch_sync)]
    fn preload_images(&self, scene: &Scene, opts: &ImageOptions) -> HashSet<String> {
        let uncached = self.uncached_images(scene, opts);
        let fetched = fetch_images_sync(&uncached, opts.fetch_timeout);
        self.cache_images(&uncached, fetched)
    }

    /// Preloads all external images refs in the scene into the cache
    /// asynchronously.
    ///
    /// Used on WASM targets and on bare-metal with `fetch-async` feature.
    /// Returns the `href`s of images that failed to load.
    #[cfg(fetch_async)]
    async fn preload_images_async(
        &self,
        scene: &Scene,
        opts: &ImageOptions<'_>,
    ) -> HashSet<String> {
        let uncached = self.uncached_images(scene, opts);
        let fetches = uncached.iter().map(|&href| async move {
            #[cfg(not(target_arch = "wasm32"))]
            let image = fetch_image_async(href, opts.fetch_timeout).await;
            #[cfg(target_arch = "wasm32")]
            let image = fetch_image_async(href).await;
            image.map(|image| (href.clone(), image))
        });
        let fetched = join_all(fetches).await.into_iter().flatten().collect();

        self.cache_images(&uncached, fetched)
    }

    /// Returns the remote images of the scene that must be fetched.
    ///
    /// # Note
    /// Grows the cache so it can hold every image of the scene.
    #[cfg(fetch_any)]
    fn uncached_images<'a>(&self, scene: &'a Scene, opts: &ImageOptions<'_>) -> Vec<&'a String> {
        // the resolver loads images itself
        if opts.href_string_resolver.is_some() {
            return Vec::new();
        }

        let refs = scene.image_refs();
        let mut cache = self.image_cache.lock();

        if let Some(cap) = NonZeroUsize::new(refs.len())
            && cap > cache.cap()
        {
            cache.resize(cap);
        }

        // `cache.get` promotes the images to the MRU pos; so they aren't evicted when
        // fetching new images
        refs.iter()
            .filter(|href| is_remote_image(href))
            .filter(|href| Self::must_refetch_image(href, opts) || cache.get(*href).is_none())
            .collect()
    }

    /// Caches the fetched images and returns the `href`s that failed to load.
    #[cfg(fetch_any)]
    fn cache_images(
        &self,
        requested: &[&String],
        fetched: Vec<(String, CachedImage)>,
    ) -> HashSet<String> {
        let mut failed = requested
            .iter()
            .map(|&href| href.clone())
            .collect::<HashSet<_>>();
        let mut cache = self.image_cache.lock();

        for (href, image) in fetched {
            failed.remove(&href);
            cache.push(href, image);
        }

        failed
    }

    /// Returns `true` if the image referenced by `href` must be freshly
    /// fetched.
    #[cfg(fetch_any)]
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

    /// Computes the layout of the scene and renders it with `render`.
    fn render<F, R>(&mut self, scene: &Scene, render: F) -> R
    where
        F: FnOnce(&LaidOutScene, &mut FontRegistry, &ImageCache) -> R,
    {
        let laid_out = LaidOutScene::new(scene, &mut self.fonts);
        let output = render(&laid_out, &mut self.fonts, &self.image_cache);
        self.fonts.end_render();
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        builders::{
            Block,
            Image,
        },
        capabilities::{
            Background,
            Dimensions,
            FilterEffects,
        },
        filters::Filter,
        layout::ImageSource,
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
            TextStyle,
        },
        layout::StencilScope,
        primitives::FontWeight,
    };

    #[cfg(not(target_arch = "wasm32"))]
    fn vectorize_texts(fonts: FontRegistry, texts: Vec<Text>) -> String {
        let mut scene = Scene::new(Column::new().finish());

        for text in texts {
            scene.append_child(scene.root_id(), text.finish());
        }

        Engine::new(EngineOptions::default().fonts(fonts))
            .vectorize(&scene, &VectorizeOptions::default())
            .unwrap()
            .0
    }

    /// Returns a font registry with color bitmap glyphs.
    #[cfg(not(target_arch = "wasm32"))]
    fn bitmap_fonts() -> FontRegistry {
        FontRegistry::new()
            .load_font(
                "Noto Color Emoji",
                include_bytes!("../../tests/fixtures/NotoColorEmoji.ttf"),
            )
            .default_family("Noto Color Emoji")
    }

    /// Returns the portion of the SVG drawn before the `<defs>` section.
    #[cfg(not(target_arch = "wasm32"))]
    fn drawn(svg: &str) -> &str {
        &svg[..svg.find("<defs>").unwrap()]
    }

    /// Returns a font registry with color glyphs having layered outlines
    /// (`COLRv0`).
    #[cfg(not(target_arch = "wasm32"))]
    fn layered_fonts() -> FontRegistry {
        FontRegistry::new()
            .load_font(
                "Twemoji",
                include_bytes!("../../tests/fixtures/Twemoji.ttf"),
            )
            .default_family("Twemoji")
    }

    /// Palette colors of layers of `🫐` from Twemoji
    #[cfg(not(target_arch = "wasm32"))]
    const BLUEBERRIES_LAYERS: [&str; 3] = [
        r#"fill="rgb(92,145,59)""#,
        r#"fill="rgb(88,100,183)""#,
        r#"fill="rgb(170,141,216)""#,
    ];

    #[test]
    fn can_be_sent_between_threads() {
        fn assert_send_sync<T>()
        where
            T: Send + Sync,
        {
        }

        assert_send_sync::<Engine>();
        assert_send_sync::<FontRegistry>();
        assert_send_sync::<Scene>();
    }

    #[test]
    #[cfg(fetch_async)]
    fn async_renders_can_be_sent_between_threads() {
        fn assert_send<T>(_: T)
        where
            T: Send,
        {
        }

        let mut engine = Engine::new(EngineOptions::default());
        let scene = Scene::new(Block::new().finish());
        assert_send(engine.rasterize_async(&scene, &RasterizeOptions::default()));
    }

    #[test]
    fn clones_have_local_fonts_and_shared_images() {
        let engine = Engine::new(EngineOptions::default());
        let mut clone = engine.clone();
        clone.append_font(
            "code",
            include_bytes!("../../tests/fixtures/Inconsolata.ttf"),
        );

        assert!(engine.fonts.system.db().is_empty());
        assert!(Arc::ptr_eq(&engine.image_cache, &clone.image_cache));
    }

    #[test]
    fn sizes_shadow_filter_region_to_node() {
        let mut engine = Engine::new(EngineOptions::default());
        let scene = Scene::new(
            Block::new()
                .size((100, 50))
                .background(Color::rgb(255, 255, 255))
                .fx(Filter::drop_shadow(0.0, 4.0, 8.0, Color::rgb(0, 0, 0)))
                .finish(),
        );

        let (svg, _) = engine
            .vectorize(&scene, &VectorizeOptions::default())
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
    fn scales_svg_image_to_layout_size() {
        let mut engine = Engine::new(EngineOptions::default());
        let markup = r#"<svg width="16" height="16" viewBox="0 0 16 16"><rect width="16" height="16" /></svg>"#;
        let scene = Scene::new(
            Image::new(ImageSource::svg(markup), 16.0, 16.0)
                .size((64, 32))
                .finish(),
        );

        let (svg, _) = engine
            .vectorize(&scene, &VectorizeOptions::default())
            .unwrap();

        assert!(svg.contains(&format!(
            r#"<svg width="64" height="32" viewBox="0 0 16 16">{markup}</svg>"#
        )));
    }

    #[test]
    fn scales_raster_image() {
        let mut engine = Engine::new(EngineOptions::default());
        let scene = Scene::new(
            Block::new()
                .size((10, 6))
                .background(Color::rgb(255, 0, 0))
                .finish(),
        );

        let (pixmap, size) = engine
            .rasterize(&scene, &RasterizeOptions::default())
            .unwrap();
        assert_eq!((pixmap.width(), pixmap.height()), (10, 6));
        assert_eq!((size.width(), size.height()), (10.0, 6.0));

        let (pixmap, size) = engine
            .rasterize(&scene, &RasterizeOptions::default().scale(2.0))
            .unwrap();
        assert_eq!((pixmap.width(), pixmap.height()), (20, 12));
        assert_eq!((size.width(), size.height()), (10.0, 6.0));

        // drawing should be scaled too
        let corner = pixmap.pixel(19, 11).unwrap();
        assert_eq!(
            (corner.red(), corner.green(), corner.blue(), corner.alpha()),
            (255, 0, 0, 255)
        );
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

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn defines_repeated_bitmap_glyphs_once() {
        let svg = vectorize_texts(
            bitmap_fonts(),
            vec![
                Text::new("🫐🫐🥦").font_size(16.0),
                Text::new("🫐").font_size(16.0),
            ],
        );

        assert_eq!(svg.matches("<image").count(), 2);
        assert_eq!(svg.matches("<use").count(), 4);
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn shares_bitmap_glyphs_among_sizes() {
        let svg = vectorize_texts(
            bitmap_fonts(),
            vec![
                Text::new("🫐").font_size(16.0),
                Text::new("🫐").font_size(40.0),
            ],
        );

        assert_eq!(svg.matches("<image").count(), 1);
        assert!(svg.contains(r#"width="136" height="128""#));
        assert_eq!(svg.matches("<use").count(), 2);
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn draws_bitmap_glyphs_above_vector_stencil() {
        let svg = vectorize_texts(
            bitmap_fonts(),
            vec![
                Text::new("🫐🫐")
                    .font_size(16.0)
                    .stencil(Color::rgb(255, 0, 0))
                    .stencil_scope(StencilScope::VectorGlyphs),
            ],
        );

        assert_eq!(svg.matches("<image").count(), 1);
        assert_eq!(drawn(&svg).matches("<use").count(), 2);
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn masks_bitmap_glyphs_with_all_glyphs_stencil() {
        let svg = vectorize_texts(
            bitmap_fonts(),
            vec![
                Text::new("🫐🫐")
                    .font_size(16.0)
                    .stencil(Color::rgb(255, 0, 0))
                    .stencil_scope(StencilScope::AllGlyphs),
            ],
        );

        // drawn only through the mask
        assert_eq!(svg.matches("<image").count(), 1);
        assert_eq!(svg.matches("<use").count(), 2);
        assert!(!drawn(&svg).contains("<use"));
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn rasterizes_bitmap_glyphs() {
        let scene = Scene::new(Text::new("🫐").font_size(16.0).finish());
        let (pixmap, _) = Engine::new(EngineOptions::default().fonts(bitmap_fonts()))
            .rasterize(&scene, &RasterizeOptions::default())
            .unwrap();

        // blueberry color
        let pixel = pixmap.pixel(8, 8).unwrap();
        assert_eq!(
            (pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()),
            (48, 63, 159, 255)
        );
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn draws_layered_color_glyphs_as_paths() {
        let svg = vectorize_texts(layered_fonts(), vec![Text::new("🫐").font_size(16.0)]);

        assert!(!svg.contains("<image"));

        // from bottom layer to top
        let positions: Vec<usize> = BLUEBERRIES_LAYERS
            .iter()
            .map(|fill| svg.find(fill).unwrap())
            .collect();
        assert!(positions.is_sorted());
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn draws_layered_color_glyphs_above_vector_stencil() {
        let svg = vectorize_texts(
            layered_fonts(),
            vec![
                Text::new("🫐")
                    .font_size(16.0)
                    .stencil(Color::rgb(255, 0, 0))
                    .stencil_scope(StencilScope::VectorGlyphs),
            ],
        );

        let leaf = BLUEBERRIES_LAYERS[0];
        assert!(drawn(&svg).contains(leaf));
        assert_eq!(svg.matches(leaf).count(), 1);
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn masks_layers_color_glyphs_with_all_glyphs_stencil() {
        let svg = vectorize_texts(
            layered_fonts(),
            vec![
                Text::new("🫐")
                    .font_size(16.0)
                    .stencil(Color::rgb(255, 0, 0))
                    .stencil_scope(StencilScope::AllGlyphs),
            ],
        );

        // drawn only through the mask
        let leaf = BLUEBERRIES_LAYERS[0];
        assert!(svg.contains(leaf));
        assert!(!drawn(&svg).contains(leaf));
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn rasterizes_layered_color_glyphs() {
        let scene = Scene::new(Text::new("🥦").font_size(16.0).finish());
        let (pixmap, _) = Engine::new(EngineOptions::default().fonts(layered_fonts()))
            .rasterize(&scene, &RasterizeOptions::default())
            .unwrap();

        // emoji pixel color
        let pixel = pixmap.pixel(6, 10).unwrap();
        assert_eq!(
            (pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()),
            (62, 114, 29, 255)
        );
    }

    #[cfg(fetch_sync)]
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
        /// Returns the server URL and the number of requests served.
        fn serve() -> (String, Arc<AtomicUsize>) {
            serve_with(true)
        }

        /// Serves [`IMAGE`] / `404` response if `found` is `false`; on a local
        /// port after [`DELAY`].
        ///
        /// Returns the server URL and the number of requests served.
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
            let scene = scene(&url, 6);
            let mut engine = Engine::new(EngineOptions::default());
            engine
                .rasterize(&scene, &RasterizeOptions::default())
                .unwrap();

            assert_eq!(requests.load(Ordering::SeqCst), 6);
            assert_eq!(engine.image_cache.lock().len(), 6);
        }

        #[test]
        fn reuses_cached_images() {
            let (url, requests) = serve();
            let scene = scene(&url, 3);
            let mut engine = Engine::new(EngineOptions::default());
            let options = RasterizeOptions::default();

            engine.rasterize(&scene, &options).unwrap();
            engine.rasterize(&scene, &options).unwrap();

            assert_eq!(requests.load(Ordering::SeqCst), 3);
        }

        #[test]
        fn skips_timed_out_images() {
            let (url, _) = serve();
            let scene = scene(&url, 1);
            let mut engine = Engine::new(EngineOptions::default());
            let options = RasterizeOptions {
                image: ImageOptions {
                    fetch_timeout: Some(DELAY / 4),
                    ..Default::default()
                },
                ..Default::default()
            };

            let start = Instant::now();
            engine.rasterize(&scene, &options).unwrap();

            assert!(start.elapsed() < DELAY, "fetched for {:?}", start.elapsed());
            assert_eq!(engine.image_cache.lock().len(), 0);
        }

        #[test]
        fn loads_failed_images_once_per_render() {
            let (url, requests) = serve_with(false);
            let scene = scene(&url, 2);
            let mut engine = Engine::new(EngineOptions::default());
            let options = RasterizeOptions::default();

            engine.rasterize(&scene, &options).unwrap();
            assert_eq!(requests.load(Ordering::SeqCst), 2);

            // failed images are retried on the next render
            engine.rasterize(&scene, &options).unwrap();
            assert_eq!(requests.load(Ordering::SeqCst), 4);
            assert_eq!(engine.image_cache.lock().len(), 0);
        }

        #[test]
        fn uses_custom_href_resolver() {
            let (url, requests) = serve();
            let scene = scene(&url, 2);
            let mut engine = Engine::new(EngineOptions::default());
            let resolved = Arc::new(AtomicUsize::new(0));
            let counter = resolved.clone();
            let options = RasterizeOptions::default().image(
                ImageOptions::default().href_string_resolver(move |_, _| {
                    counter.fetch_add(1, Ordering::SeqCst);
                    Some(ImageKind::PNG(Arc::new(IMAGE.to_vec())))
                }),
            );

            engine.rasterize(&scene, &options).unwrap();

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
                .rasterize(&scene, &RasterizeOptions::default())
                .unwrap();

            assert_eq!(engine.image_cache.lock().len(), 0);
        }
    }
}
