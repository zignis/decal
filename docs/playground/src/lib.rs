use decal::prelude::*;
pub use error::ScriptError;
use files::Files;
use rhai::Dynamic;
use smart_default::SmartDefault;
use std::{
    collections::HashMap,
    error::Error,
    panic,
};
use wasm_bindgen::prelude::wasm_bindgen;
use web_time::Instant;

mod api;
mod error;
mod files;
mod translate;

/// Throws panics as errors.
#[wasm_bindgen(start)]
fn start() {
    panic::set_hook(Box::new(|info| {
        let msg = info.payload_as_str().unwrap_or("unknown error");
        wasm_bindgen::throw_str(msg)
    }));
}

/// Options of the engine.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, SmartDefault)]
pub struct Options {
    /// Renders a raster image.
    pub png: bool,
    #[default(1.0)]
    pub scale: f32,
    pub debug: bool,
    #[default(DEFAULT_DEBUG_BLOCK_OUTLINE_COLOR.to_string())]
    pub debug_block_outline_color: String,
    #[default(DEFAULT_DEBUG_TEXT_OUTLINE_COLOR.to_string())]
    pub debug_text_outline_color: String,
    pub shape_rendering: String,
    pub text_rendering: String,
    pub image_rendering: String,
    pub svg_dimensions: String,
    pub svg_width: String,
    pub svg_height: String,
    pub omit_svg_xmlns: bool,
    pub omit_generator: bool,
}

#[wasm_bindgen]
impl Options {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }
}

impl Options {
    fn vectorize_options(&self) -> VectorizeOptions {
        let dimensions = match &*self.svg_dimensions {
            "layout" => SvgDimensions::Layout,
            "custom" => SvgDimensions::Custom {
                width: self.svg_width.clone(),
                height: self.svg_height.clone(),
            },
            _ => SvgDimensions::Omit,
        };

        self.debug_options()
            .svg_dimensions(dimensions)
            .omit_svg_xmlns(self.omit_svg_xmlns)
            .omit_generator(self.omit_generator)
    }

    /// Returns the options that also apply to a PNG.
    fn debug_options(&self) -> VectorizeOptions {
        VectorizeOptions::default()
            .debug(self.debug)
            .debug_block_outline_color(Color::parse(&self.debug_block_outline_color))
            .debug_text_outline_color(Color::parse(&self.debug_text_outline_color))
    }

    fn rasterize_options(&self) -> RasterizeOptions<'static> {
        RasterizeOptions::default()
            .vectorize_options(self.debug_options())
            .scale(self.scale)
            .shape_rendering(self.shape_rendering.parse().unwrap_or_default())
            .text_rendering(self.text_rendering.parse().unwrap_or_default())
            .image_rendering(self.image_rendering.parse().unwrap_or_default())
    }
}

/// A rendered scene.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug)]
pub struct Output {
    /// The SVG / PNG.
    pub bytes: Vec<u8>,
    /// The scene as JSON.
    pub json: String,
    pub width: f32,
    pub height: f32,
    /// Time (ms) taken to vectorize / rasterize the scene.
    pub time: f64,
    /// Font families of the scene.
    pub families: Vec<String>,
    /// Font weights of the scene.
    pub weights: Vec<u16>,
    /// Whether the scene has italic text.
    pub italic: bool,
    /// Images of the scene that are not loaded.
    pub missing_images: Vec<String>,
}

#[wasm_bindgen]
pub struct Playground {
    engine: Engine,
    scripts: rhai::Engine,
    /// Data URLs of the loaded images.
    images: HashMap<String, String>,
}

#[wasm_bindgen]
impl Playground {
    /// `default_family` is used for text without a font family.
    #[wasm_bindgen(constructor)]
    pub fn new(default_family: &str) -> Self {
        let fonts = FontRegistry::new().default_family(default_family);

        Self {
            engine: Engine::new(EngineOptions::default().fonts(fonts)),
            scripts: api::engine(),
            images: HashMap::new(),
        }
    }

    pub fn add_font(&mut self, family: &str, data: Vec<u8>) {
        self.engine.append_font(family, data);
    }

    /// Adds an image that scenes can use by its `href`.
    pub fn add_image(&mut self, href: String, data_url: String) {
        self.images.insert(href, data_url);
    }

    pub fn render(&mut self, source: &str, options: &Options) -> Result<Output, ScriptError> {
        let scene = self.scene(source)?;
        self.render_scene(&scene, options)
            .map_err(|error| ScriptError::new(cause(&*error), source, None))
    }
}

impl Playground {
    /// Reads the source of a scene.
    fn scene(&self, source: &str) -> Result<Scene, ScriptError> {
        if source.trim_start().starts_with('{') {
            return serde_json::from_str(source)
                .map_err(|error| ScriptError::from_json(&error, source));
        }

        let script = translate::translate(source)?;
        let output = self
            .scripts
            .eval::<Dynamic>(&script.code)
            .map_err(|error| ScriptError::from_script(error, &script, source))?;

        output.try_cast().ok_or_else(|| {
            let message = "the code must end with a scene".to_string();
            ScriptError::new(message, source, None)
        })
    }

    fn render_scene(&mut self, scene: &Scene, options: &Options) -> Result<Output, Box<dyn Error>> {
        let json = serde_json::to_string(scene)?;
        // browsers do not load images inside of an SVG
        let mut files = Files::default();
        let mut with_images = serde_json::to_value(scene)?;
        files.collect(&mut with_images, &self.images);
        let scene: Scene = serde_json::from_value(with_images)?;

        let (bytes, size, time) = if options.png {
            let options = options.rasterize_options();
            let start = Instant::now();
            let (pixmap, size) = self.engine.rasterize(&scene, &options)?;
            let time = start.elapsed();
            (pixmap.encode_png()?, size, time)
        } else {
            let options = options.vectorize_options();
            let start = Instant::now();
            let (svg, size) = self.engine.vectorize(&scene, &options)?;
            (svg.into_bytes(), size, start.elapsed())
        };

        Ok(Output {
            bytes,
            json,
            width: size.width(),
            height: size.height(),
            time: time.as_secs_f64() * 1000.0,
            families: files.families.into_iter().collect(),
            weights: files.weights.into_iter().collect(),
            italic: files.italic,
            missing_images: files.missing_images.into_iter().collect(),
        })
    }
}

/// Returns the message of the innermost error.
fn cause(mut error: &dyn Error) -> String {
    while let Some(source) = error.source() {
        error = source;
    }

    error.to_string()
}
