use crate::primitives::{
    Color,
    Size,
};
use smart_default::SmartDefault;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;
use std::{
    fmt::{
        Debug,
        Formatter,
    },
    sync::Arc,
};
use tiny_skia::Transform;
use usvg::{
    ImageKind,
    ImageRendering,
    ShapeRendering,
    TextRendering,
};

/// Controls how width and height attributes are emitted on the `<svg>` element.
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub enum SvgDimensions {
    /// Omit explicit `width` and `height` attributes. The SVG will rely solely
    /// on its `viewBox`.
    #[default]
    Omit,
    /// Use the computed layout size, from the root node of the scene, for the
    /// `width` and `height` attributes.
    Layout,
    /// Use custom values for the `width` and `height` attributes.
    Custom {
        /// The value used for the `width` attribute.
        width: String,
        /// The value used for the `height` attribute.
        height: String,
    },
}

/// The default value of [`VectorizeOptions::debug_block_outline_color`].
pub const DEFAULT_DEBUG_BLOCK_OUTLINE_COLOR: Color = Color::rgb(214, 64, 159);

/// The default value of [`VectorizeOptions::debug_text_outline_color`].
pub const DEFAULT_DEBUG_TEXT_OUTLINE_COLOR: Color = Color::rgb(0, 162, 199);

/// Options controlling scene vectorization output.
#[derive(Debug, Clone, SmartDefault)]
#[non_exhaustive]
pub struct VectorizeOptions {
    /// Controls how `width` and `height` are emitted on the `<svg>` element.
    pub svg_dimensions: SvgDimensions,
    /// Omits the `xmlns` attribute when set to `true`.
    pub omit_svg_xmlns: bool,
    /// Omits the generator comment when set to `true`.
    pub omit_generator: bool,
    /// Outlines the layout box of every node when set to `true`. The outlines
    /// are drawn above the scene so clips, filters and opacity do not apply to
    /// them.
    pub debug: bool,
    /// The color of the debug outlines of all nodes except text. Defaults to
    /// [`DEFAULT_DEBUG_BLOCK_OUTLINE_COLOR`].
    #[default(DEFAULT_DEBUG_BLOCK_OUTLINE_COLOR)]
    pub debug_block_outline_color: Color,
    /// The color of the debug outlines of text nodes. Defaults to
    /// [`DEFAULT_DEBUG_TEXT_OUTLINE_COLOR`].
    #[default(DEFAULT_DEBUG_TEXT_OUTLINE_COLOR)]
    pub debug_text_outline_color: Color,
}

impl VectorizeOptions {
    /// Sets [`VectorizeOptions::svg_dimensions`].
    pub fn svg_dimensions(mut self, value: SvgDimensions) -> Self {
        self.svg_dimensions = value;
        self
    }

    /// Sets [`VectorizeOptions::omit_svg_xmlns`].
    pub fn omit_svg_xmlns(mut self, value: bool) -> Self {
        self.omit_svg_xmlns = value;
        self
    }

    /// Sets [`VectorizeOptions::omit_generator`].
    pub fn omit_generator(mut self, value: bool) -> Self {
        self.omit_generator = value;
        self
    }

    /// Sets [`VectorizeOptions::debug`].
    pub fn debug(mut self, value: bool) -> Self {
        self.debug = value;
        self
    }

    /// Sets [`VectorizeOptions::debug_block_outline_color`].
    pub fn debug_block_outline_color(mut self, value: Color) -> Self {
        self.debug_block_outline_color = value;
        self
    }

    /// Sets [`VectorizeOptions::debug_text_outline_color`].
    pub fn debug_text_outline_color(mut self, value: Color) -> Self {
        self.debug_text_outline_color = value;
        self
    }
}

/// Resolver function for [Data URL](https://developer.mozilla.org/en-US/docs/Web/HTTP/Basics_of_HTTP/Data_URIs) based image references.
///
/// This function will be called with mime, decoded base64 data, and parsing
/// options.
pub type ImageHrefDataResolver<'a> =
    Arc<dyn Fn(&str, Arc<Vec<u8>>, &usvg::Options) -> Option<ImageKind> + Send + Sync + 'a>;

/// Resolver for string-based image references.
///
/// This function will be called with image href and parsing options.
pub type ImageHrefStringResolver<'a> =
    Arc<dyn Fn(&str, &usvg::Options) -> Option<ImageKind> + Send + Sync + 'a>;

/// Function for filtering out the images to cache.
pub type CacheIgnoreFn = Arc<dyn Fn(&str) -> bool + Send + Sync>;

/// The default value of [`ImageOptions::fetch_timeout`].
#[cfg(not(target_arch = "wasm32"))]
pub const DEFAULT_FETCH_TIMEOUT: Duration = Duration::from_secs(30);

/// Configuration options controlling image loading and caching behavior.
#[derive(Clone, SmartDefault)]
#[non_exhaustive]
pub struct ImageOptions<'a> {
    /// Disables image caching entirely when set to `true`.
    pub disable_caching: bool,
    /// A list of image `href`s that should bypass the cache.
    pub cache_ignore_list: Vec<String>,
    /// A predicate used to determine whether a given `href` should bypass the
    /// cache.
    pub cache_ignore_fn: Option<CacheIgnoreFn>,
    /// Optional resolver for data-based image references.
    pub href_data_resolver: Option<ImageHrefDataResolver<'a>>,
    /// Optional resolver for string-based image references.
    pub href_string_resolver: Option<ImageHrefStringResolver<'a>>,
    /// The maximum duration of a request fetching a remote image. Defaults to
    /// [`DEFAULT_FETCH_TIMEOUT`].
    #[cfg(not(target_arch = "wasm32"))]
    #[default(Some(DEFAULT_FETCH_TIMEOUT))]
    pub fetch_timeout: Option<Duration>,
}

impl<'a> ImageOptions<'a> {
    /// Sets [`ImageOptions::disable_caching`].
    pub fn disable_caching(mut self, value: bool) -> Self {
        self.disable_caching = value;
        self
    }

    /// Sets [`ImageOptions::cache_ignore_list`].
    pub fn cache_ignore_list<I, S>(mut self, hrefs: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.cache_ignore_list = hrefs.into_iter().map(Into::into).collect();
        self
    }

    /// Sets [`ImageOptions::cache_ignore_fn`].
    pub fn cache_ignore_fn<F>(mut self, ignore: F) -> Self
    where
        F: Fn(&str) -> bool + Send + Sync + 'static,
    {
        self.cache_ignore_fn = Some(Arc::new(ignore));
        self
    }

    /// Sets [`ImageOptions::href_data_resolver`].
    pub fn href_data_resolver<F>(mut self, resolve: F) -> Self
    where
        F: Fn(&str, Arc<Vec<u8>>, &usvg::Options) -> Option<ImageKind> + Send + Sync + 'a,
    {
        self.href_data_resolver = Some(Arc::new(resolve));
        self
    }

    /// Sets [`ImageOptions::href_string_resolver`].
    pub fn href_string_resolver<F>(mut self, resolve: F) -> Self
    where
        F: Fn(&str, &usvg::Options) -> Option<ImageKind> + Send + Sync + 'a,
    {
        self.href_string_resolver = Some(Arc::new(resolve));
        self
    }

    /// Sets [`ImageOptions::fetch_timeout`].
    #[cfg(not(target_arch = "wasm32"))]
    pub fn fetch_timeout(mut self, value: Option<Duration>) -> Self {
        self.fetch_timeout = value;
        self
    }
}

impl Debug for ImageOptions<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let mut dbg = f.debug_struct("ImageOptions");
        dbg.field("disable_caching", &self.disable_caching)
            .field("cache_ignore_list", &self.cache_ignore_list);
        #[cfg(not(target_arch = "wasm32"))]
        dbg.field("fetch_timeout", &self.fetch_timeout);
        dbg.finish()
    }
}

/// Options controlling scene rasterization behavior.
#[derive(Debug, Clone, SmartDefault)]
#[non_exhaustive]
pub struct RasterizeOptions<'a> {
    /// The options used during the scene vectorization stage.
    pub vectorize_options: VectorizeOptions,
    /// Controls shape rendering quality and hinting.
    pub shape_rendering: ShapeRendering,
    /// Controls text rendering quality and hinting.
    pub text_rendering: TextRendering,
    /// Controls image rendering quality.
    pub image_rendering: ImageRendering,
    /// Transform applied to the scene before rasterization.
    pub root_transform: Transform,
    /// Scaling for the raster image.
    #[default(1.0)]
    pub scale: f32,
    /// Maximum width and height of the raster image in pixels (infinite by
    /// default). Scenes larger than this are an error and are not drawn.
    pub max_size: Option<Size<u32>>,
    /// Image loading and caching options.
    pub image: ImageOptions<'a>,
}

impl<'a> RasterizeOptions<'a> {
    /// Sets [`RasterizeOptions::vectorize_options`].
    pub fn vectorize_options(mut self, value: VectorizeOptions) -> Self {
        self.vectorize_options = value;
        self
    }

    /// Sets [`RasterizeOptions::shape_rendering`].
    pub fn shape_rendering(mut self, value: ShapeRendering) -> Self {
        self.shape_rendering = value;
        self
    }

    /// Sets [`RasterizeOptions::text_rendering`].
    pub fn text_rendering(mut self, value: TextRendering) -> Self {
        self.text_rendering = value;
        self
    }

    /// Sets [`RasterizeOptions::image_rendering`].
    pub fn image_rendering(mut self, value: ImageRendering) -> Self {
        self.image_rendering = value;
        self
    }

    /// Sets [`RasterizeOptions::root_transform`].
    pub fn root_transform(mut self, value: Transform) -> Self {
        self.root_transform = value;
        self
    }

    /// Sets [`RasterizeOptions::scale`].
    pub fn scale(mut self, value: f32) -> Self {
        self.scale = value;
        self
    }

    /// Sets [`RasterizeOptions::max_size`] to a width and height.
    pub fn max_size(mut self, value: (u32, u32)) -> Self {
        self.max_size = Some(Size::from_values(value.0, value.1));
        self
    }

    /// Sets [`RasterizeOptions::image`].
    pub fn image(mut self, value: ImageOptions<'a>) -> Self {
        self.image = value;
        self
    }
}
