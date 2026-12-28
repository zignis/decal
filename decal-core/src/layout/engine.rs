use crate::{
    error::{
        RasterizeError,
        VectorizeError,
    },
    layout::{
        ImageCache,
        LaidOutScene,
        RasterizeOptions,
        Scene,
        VectorizeOptions,
        font::FontRegistry,
    },
    primitives::Size,
};
#[cfg(not(fetch_sync))]
use hashbrown::HashSet;
use smart_default::SmartDefault;
use std::{
    fmt::Write,
    num::NonZeroUsize,
};
use tiny_skia::Pixmap;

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
            image_cache: ImageCache::new(options.image_cache_capacity),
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
        self.image_cache.clear();
    }

    /// Rasterizes the given scene into a [`Pixmap`].
    ///
    /// # Note for WASM usage
    /// On WASM targets, this synchronous method cannot perform network
    /// requests. If your scene references external images, they will fail to
    #[cfg_attr(
        feature = "fetch-async",
        doc = " load. You must use [`rasterize_async`](Engine::rasterize_async) instead, or"
    )]
    #[cfg_attr(
        not(feature = "fetch-async"),
        doc = " load. You must use `rasterize_async` instead, or"
    )]
    /// provide a custom `href_string_resolver` in [`ImageOptions`].
    ///
    /// Returns the pixmap and the size of the scene before scaling.
    ///
    /// [`ImageOptions`]: crate::layout::ImageOptions
    pub fn rasterize(
        &mut self,
        scene: &Scene,
        options: &RasterizeOptions,
    ) -> Result<(Pixmap, Size<f32>), RasterizeError> {
        #[cfg(fetch_sync)]
        let failed = self.image_cache.preload(scene, &options.image);
        #[cfg(not(fetch_sync))]
        let failed = HashSet::new();
        let output = self.render(scene, |scene, fonts, image_cache| {
            scene.rasterize(fonts, image_cache, &failed, options)
        });
        self.image_cache.cleanup(&options.image);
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
    #[cfg(feature = "fetch-async")]
    pub async fn rasterize_async(
        &mut self,
        scene: &Scene,
        options: &RasterizeOptions<'_>,
    ) -> Result<(Pixmap, Size<f32>), RasterizeError> {
        let failed = self.image_cache.preload_async(scene, &options.image).await;
        let output = self.render(scene, |scene, fonts, image_cache| {
            scene.rasterize(fonts, image_cache, &failed, options)
        });
        self.image_cache.cleanup(&options.image);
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
    #[cfg(feature = "grid")]
    use crate::{
        builders::Grid,
        capabilities::SelfAlignment,
        grid,
    };
    use crate::{
        builders::{
            Block,
            Image,
            Path,
        },
        capabilities::{
            Background,
            Border,
            Dimensions,
            Drawable,
            FilterEffects,
            Transformation,
        },
        filters::Filter,
        layout::ImageSource,
        primitives::{
            BorderStyle,
            Color,
            LinearGradient,
            PathData,
            StrokeJoin,
            Transform,
        },
    };
    use std::sync::Arc;

    /// Rasterizes a block with red border of the given style. Returns the alpha
    /// at each of the given pixels.
    fn border_alphas<const N: usize>(
        size: (f32, f32),
        width: f32,
        style: BorderStyle,
        pixels: [(u32, u32); N],
    ) -> [u8; N] {
        let mut engine = Engine::new(EngineOptions::default());
        let scene = Scene::new(
            Block::new()
                .size(size)
                .border_width(width)
                .border(Color::rgb(255, 0, 0))
                .border_style(style)
                .finish(),
        );

        let (pixmap, _) = engine
            .rasterize(&scene, &RasterizeOptions::default())
            .unwrap();
        pixels.map(|(x, y)| pixmap.pixel(x, y).unwrap().alpha())
    }

    fn triangle() -> PathData {
        PathData::polygon([(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)])
    }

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
    #[cfg(feature = "fetch-async")]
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
        assert!(Arc::ptr_eq(&engine.image_cache.0, &clone.image_cache.0));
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
    fn skips_nodes_seen_edge_on() {
        let mut engine = Engine::new(EngineOptions::default());
        let mut scene = Scene::new(Block::new().size((20, 20)).finish());
        let transforms = [
            Transform::new().rotate_y(90.0),
            Transform::new().rotate_x(90.0),
            Transform::new().scale(0.0),
        ];

        for transform in transforms {
            let child = Block::new()
                .size((20, 20))
                .background(Color::rgb(255, 0, 0))
                .transform(transform)
                .finish();
            let grandchild = Block::new()
                .size(10)
                .background(Color::rgb(0, 0, 255))
                .finish();
            let id = scene.append_child(scene.root_id(), child);
            scene.append_child(id, grandchild);
        }

        // nodes after skipped ones are still drawn
        let sibling = Block::new()
            .size((20, 20))
            .background(Color::rgb(0, 255, 0))
            .finish();
        scene.append_child(scene.root_id(), sibling);

        let (svg, _) = engine
            .vectorize(&scene, &VectorizeOptions::default())
            .unwrap();

        assert!(!svg.contains("rgb(255,0,0)"));
        assert!(!svg.contains("rgb(0,0,255)"));
        assert!(svg.contains("rgb(0,255,0)"));
    }

    #[test]
    #[cfg(feature = "grid")]
    fn places_empty_spans_in_one_track() {
        let vectorize = |span: u16| {
            let mut scene = Scene::new(Grid::new().size((20, 20)).finish());
            let child = Block::new()
                .size((10, 10))
                .background(Color::rgb(255, 0, 0))
                .grid_row(grid::span(span))
                .grid_column(grid::span(span));
            scene.append_child(scene.root_id(), child.finish());

            Engine::new(EngineOptions::default())
                .vectorize(&scene, &VectorizeOptions::default())
                .unwrap()
                .0
        };

        assert_eq!(vectorize(0), vectorize(1));
    }

    #[test]
    fn rasterizes_rotated_nodes() {
        let mut engine = Engine::new(EngineOptions::default());
        let scene = Scene::new(
            Block::new()
                .size((20, 20))
                .background(Color::rgb(255, 0, 0))
                .transform(Transform::new().rotate_x(60.0))
                .finish(),
        );

        let (pixmap, _) = engine
            .rasterize(&scene, &RasterizeOptions::default())
            .unwrap();
        let alpha = |y: u32| pixmap.pixel(10, y).unwrap().alpha();
        assert_eq!((alpha(4), alpha(5), alpha(14), alpha(15)), (0, 255, 255, 0));
    }

    #[test]
    fn leaves_gaps_between_dashes() {
        // dash over the corner, gap and next dash
        let alphas = border_alphas(
            (100.0, 40.0),
            4.0,
            BorderStyle::Dashed,
            [(1, 1), (8, 1), (13, 1)],
        );
        assert_eq!(alphas, [255, 0, 255]);
    }

    #[test]
    fn leaves_gaps_between_dots() {
        // dot, gap and inside of the border
        let alphas = border_alphas(
            (40.0, 40.0),
            4.0,
            BorderStyle::Dotted,
            [(9, 2), (12, 2), (20, 20)],
        );
        assert_eq!(alphas, [255, 0, 0]);
    }

    #[test]
    fn leaves_gap_between_double_lines() {
        // outer line, gap and inner line of the left side
        let alphas = border_alphas(
            (30.0, 30.0),
            6.0,
            BorderStyle::Double,
            [(1, 15), (3, 15), (5, 15), (15, 15)],
        );
        assert_eq!(alphas, [255, 0, 255, 0]);
    }

    #[test]
    fn clips_gradient_border_to_dashes() {
        let mut engine = Engine::new(EngineOptions::default());
        let gradient = LinearGradient::right()
            .stops([(0.0, Color::rgb(255, 0, 0)), (1.0, Color::rgb(0, 0, 255))]);
        let scene = Scene::new(
            Block::new()
                .size((100, 40))
                .border_width(4)
                .border(gradient)
                .border_style(BorderStyle::Dashed)
                .finish(),
        );

        let (svg, _) = engine
            .vectorize(&scene, &VectorizeOptions::default())
            .unwrap();

        // gradient spans the border box
        assert_eq!(svg.matches("<clipPath").count(), 1);
        assert!(svg.contains(r#"fill-rule="evenodd""#));
        assert!(svg.contains(r#"clip-path="url(#"#));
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
    fn renders_path() {
        let mut engine = Engine::new(EngineOptions::default());
        let scene = Scene::new(
            Path::new(triangle())
                .fill(Color::rgb(255, 0, 0))
                .stroke(Color::rgb(0, 0, 0))
                .stroke_width(2.0)
                .stroke_join(StrokeJoin::Round)
                .finish(),
        );

        let (svg, size) = engine
            .vectorize(&scene, &VectorizeOptions::default())
            .unwrap();

        // stroke does not change the layout
        assert_eq!((size.width(), size.height()), (10.0, 10.0));
        assert!(svg.contains(r#"<path d="M0 0 L10 0 L10 10 Z" fill=""#));
        assert!(svg.contains(r#"stroke-width="2" stroke-linejoin="round""#));
    }

    #[test]
    fn skips_unpainted_path() {
        let mut engine = Engine::new(EngineOptions::default());
        let scene = Scene::new(Path::new(triangle()).finish());
      
        let (svg, _) = engine
            .vectorize(&scene, &VectorizeOptions::default())
            .unwrap();

        assert!(!svg.contains("M0 0 L10 0"));
    }

    #[test]
    fn defines_path_gradient() {
        let mut engine = Engine::new(EngineOptions::default());
        let gradient = LinearGradient::bottom()
            .stops([(0.0, Color::rgb(255, 0, 0)), (1.0, Color::rgb(0, 0, 255))]);
        let scene = Scene::new(Path::new(triangle()).fill(gradient).finish());

        let (svg, _) = engine
            .vectorize(&scene, &VectorizeOptions::default())
            .unwrap();

        assert!(svg.contains("<linearGradient"));
        assert!(svg.contains(r#"fill="url(#"#));
    }

    #[test]
    fn rasterizes_path() {
        let mut engine = Engine::new(EngineOptions::default());
        let scene = Scene::new(Path::new(triangle()).fill(Color::rgb(255, 0, 0)).finish());

        let (pixmap, _) = engine
            .rasterize(&scene, &RasterizeOptions::default())
            .unwrap();

        // inside the triangle and across its diagonal
        assert_eq!(pixmap.pixel(8, 2).unwrap().red(), 255);
        assert_eq!(pixmap.pixel(2, 8).unwrap().alpha(), 0);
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

    #[cfg(fetch_sync)]
    mod fetch {
        use super::*;
        use crate::{
            builders::Row,
            layout::{
                CachedImage,
                ImageOptions,
            },
        };
        use std::{
            io::{
                Read,
                Write as _,
            },
            net::TcpListener,
            sync::{
                LazyLock,
                atomic::{
                    AtomicUsize,
                    Ordering,
                },
            },
            thread,
            time::{
                Duration,
                Instant,
            },
        };
        #[cfg(feature = "fetch-async")]
        use tokio::runtime::Builder;
        use usvg::ImageKind;

        const DELAY: Duration = Duration::from_millis(300);
        static IMAGE: LazyLock<Vec<u8>> =
            LazyLock::new(|| Pixmap::new(8, 8).unwrap().encode_png().unwrap());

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

                    // connection stays open for more requests
                    thread::spawn(move || {
                        loop {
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
                                continue;
                            }

                            let _ = write!(
                                stream,
                                "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\n\r\n",
                                IMAGE.len()
                            );
                            let _ = stream.write_all(&IMAGE);
                        }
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
            assert_eq!(engine.image_cache.0.lock().len(), 6);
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
        #[cfg(feature = "fetch-async")]
        fn fetches_images_in_multiple_runtimes() {
            let (url, _) = serve();
            let runtimes =
                [(); 2].map(|()| Builder::new_current_thread().enable_all().build().unwrap());
            let mut engine = Engine::new(EngineOptions::default());
            let options = RasterizeOptions::default()
                .image(ImageOptions::default().fetch_timeout(Some(DELAY * 4)));

            for (i, runtime) in runtimes.iter().enumerate() {
                let scene = scene(&format!("{url}/{i}"), 1);
                runtime
                    .block_on(engine.rasterize_async(&scene, &options))
                    .unwrap();
                assert_eq!(engine.image_cache.0.lock().len(), i + 1);
            }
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
            assert_eq!(engine.image_cache.0.lock().len(), 0);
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
            assert_eq!(engine.image_cache.0.lock().len(), 0);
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

            assert_eq!(engine.image_cache.0.lock().len(), 0);
        }

        #[test]
        fn ignores_external_images_in_svg_images() {
            let (url, requests) = serve();
            let href = format!("{url}/outer.svg");
            let markup = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8">
                    <rect width="8" height="8" fill="red" />
                    <image href="{url}/nested.png" width="8" height="8" />
                    <image href="{href}" width="8" height="8" />
                </svg>"#
            );
            let mut engine = Engine::new(EngineOptions::default());
            let image = CachedImage::DeferredSvg(Arc::new(markup.into_bytes()));
            engine.image_cache.0.lock().push(href.clone(), image);
            let scene = Scene::new(Image::new(href, 8.0, 8.0).finish());

            let (pixmap, _) = engine
                .rasterize(&scene, &RasterizeOptions::default())
                .unwrap();

            let pixel = pixmap.pixel(4, 4).unwrap();
            assert_eq!((pixel.red(), pixel.green(), pixel.blue()), (255, 0, 0));
            assert_eq!(requests.load(Ordering::SeqCst), 0);
        }
    }
}
