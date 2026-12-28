use crate::{
    layout::{
        BitmapGlyph,
        ColorGlyph,
        GlyphPath,
    },
    utils::RenderCache,
};
use cosmic_text::{
    CacheKey,
    FontSystem,
    ShapeRunCache,
    SwashCache,
    fontdb::{
        Database,
        FaceInfo,
        Family,
        ID,
        Query,
        Source,
        Style,
        Weight,
    },
};
use hashbrown::{
    HashMap,
    HashSet,
};
use log::warn;
use parking_lot::Mutex;
use smart_default::SmartDefault;
#[cfg(not(target_arch = "wasm32"))]
use std::mem::replace;
use std::{
    fmt::{
        Debug,
        Formatter,
    },
    sync::Arc,
};
use swash::{
    FontRef,
    scale::ScaleContext,
    tag_from_bytes,
};

const DEFAULT_FONT_FAMILY: &str = "sans-serif";
pub(crate) const BASE_FONT_SIZE: f32 = 16.0;
pub(crate) const BASE_LINE_HEIGHT: f32 = 22.0;
/// Default distance between tab stops (number of spaces).
pub(crate) const BASE_TAB_SIZE: u16 = 8;

const RENDER_CACHE_LIMIT: u64 = 8;

/// Creates a [`FontSystem`] around `db`. This does not load the system fonts.
fn font_system(locale: String, mut db: Database) -> FontSystem {
    // generic families: https://github.com/pop-os/cosmic-text/blob/b07cb90a872cb9fec7fea1c72d734f81907fe3ad/src/font/system.rs#L278
    db.set_monospace_family("Noto Sans Mono");
    db.set_sans_serif_family("Open Sans");
    db.set_serif_family("DejaVu Serif");
    FontSystem::new_with_locale_and_db(locale, db)
}

/// Creates an empty [`FontSystem`] instance.
fn empty_font_system() -> FontSystem {
    let locale = sys_locale::get_locale().unwrap_or_else(|| String::from("en-US"));
    font_system(locale, Database::new())
}

/// The central font registry managing font loading, aliases, and resolution.
///
/// A new registry contains no fonts by default, and text is skipped until a
/// font is loaded. Load fonts with [`FontRegistry::load_font`].
#[cfg_attr(
    not(target_arch = "wasm32"),
    doc = " System fonts can be loaded with [`FontRegistry::load_system_fonts`]."
)]
///
/// Cloning a registry copies its fonts into a new font system with its own
/// caches (font data is not copied).
#[derive(Debug, SmartDefault)]
pub struct FontRegistry {
    /// The underlying [`FontSystem`] used for shaping and font lookup.
    #[default(empty_font_system())]
    pub(crate) system: FontSystem,
    /// The mapping from user-defined aliases to loaded font IDs.
    aliases: HashMap<String, Vec<ID>>,
    /// The cache mapping aliases to resolved family names.
    alias_cache: HashMap<String, String>,
    /// The [`SwashCache`] used for rendering glyphs.
    #[default(SwashCache::new())]
    pub(crate) swash_cache: SwashCache,
    /// The SVG paths of the glyph outlines.
    pub(crate) glyph_paths: RenderCache<CacheKey, Option<GlyphPath>>,
    /// The images of the color bitmap glyphs.
    pub(crate) bitmap_glyphs: RenderCache<CacheKey, Option<BitmapGlyph>>,
    /// The layers of the color glyphs made of outlines.
    pub(crate) color_glyphs: RenderCache<CacheKey, Option<ColorGlyph>>,
    /// The context used to scale color glyphs.
    pub(crate) color_scaler: ColorScaler,
    /// The font weights matched to requested weights by family.
    weight_matches: HashMap<(String, Style, u16), u16>,
    /// The default font family.
    #[default(DEFAULT_FONT_FAMILY.to_string())]
    default_family: String,
    /// Whether the system fonts are loaded.
    #[cfg(not(target_arch = "wasm32"))]
    system_fonts_loaded: bool,
    /// Log each warning once, shared with clones.
    warnings: Arc<Mutex<HashSet<String>>>,
}

impl Clone for FontRegistry {
    fn clone(&self) -> Self {
        Self {
            system: font_system(self.system.locale().to_string(), self.system.db().clone()),
            aliases: self.aliases.clone(),
            alias_cache: self.alias_cache.clone(),
            swash_cache: SwashCache::new(),
            glyph_paths: RenderCache::default(),
            bitmap_glyphs: RenderCache::default(),
            color_glyphs: RenderCache::default(),
            color_scaler: ColorScaler::default(),
            weight_matches: self.weight_matches.clone(),
            default_family: self.default_family.clone(),
            #[cfg(not(target_arch = "wasm32"))]
            system_fonts_loaded: self.system_fonts_loaded,
            warnings: self.warnings.clone(),
        }
    }
}

/// The [`ScaleContext`] used to scale color glyphs,
///
/// # Note
/// This is wrapped since it does not implement [`Debug`].
#[derive(Default)]
pub(crate) struct ColorScaler(pub(crate) ScaleContext);

impl Debug for ColorScaler {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ColorScaler").finish_non_exhaustive()
    }
}

impl FontRegistry {
    /// Creates a new font registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads a font from raw data and associates it with the provided `alias`.
    pub fn load_font<T>(mut self, alias: &str, data: T) -> Self
    where
        T: Into<Vec<u8>>,
    {
        self.append_font(alias, data);
        self
    }

    /// Loads all available system fonts into the registry. Calling this more
    /// than once has no effect.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_system_fonts(mut self) -> Self {
        if self.system_fonts_loaded {
            return self;
        }

        // `FontSystem` only picks its monospace fallbacks when it is instantiated,
        // needs to be rebuilt around the same database.
        let system = replace(
            &mut self.system,
            font_system(String::new(), Database::new()),
        );
        let (locale, mut db) = system.into_locale_and_db();
        db.load_system_fonts();
        self.system = font_system(locale, db);
        self.system_fonts_loaded = true;
        self.weight_matches.clear();
        self
    }

    /// Sets the default font family.
    pub fn default_family(mut self, alias: &str) -> Self {
        self.default_family = alias.to_string();
        self
    }

    /// Registers a font in the underlying font database.
    pub(crate) fn append_font<T>(&mut self, alias: &str, data: T)
    where
        T: Into<Vec<u8>>,
    {
        let source = Source::Binary(Arc::new(data.into()));
        let db = self.system.db_mut();
        let ids = db.load_font_source(source);
        let instances = ids
            .iter()
            .flat_map(|&id| add_weight_instances(db, id))
            .collect::<Vec<_>>();

        let alias_ids = self.aliases.entry(alias.to_string()).or_default();
        alias_ids.extend_from_slice(&ids);
        alias_ids.extend(instances);
        self.weight_matches.clear();
    }

    /// Matches the requested weight to a weight available in a font family.
    ///
    /// Returns `weight` if the family is unknown.
    pub(crate) fn match_weight(&mut self, family: &str, style: Style, weight: u16) -> u16 {
        let key = (family.to_string(), style, weight);

        if let Some(&matched) = self.weight_matches.get(&key) {
            return matched;
        }

        let db = self.system.db();
        let query = Query {
            families: &[Family::Name(family)],
            style,
            ..Query::default()
        };
        // style >>> weight
        let style = db
            .query(&query)
            .and_then(|id| db.face(id))
            .map(|face| face.style);
        let available = db
            .faces()
            .filter(|face| Some(face.style) == style)
            .filter(|face| face.families.iter().any(|(name, _)| name == family))
            .map(|face| face.weight.0)
            .collect::<Vec<_>>();
        let matched = closest_weight(&available, weight).unwrap_or(weight);
        self.weight_matches.insert(key, matched);

        matched
    }

    /// Resolves the font family used for text, with fallback to
    /// [`DEFAULT_FONT_FAMILY`].
    pub(crate) fn resolve_text_family(&mut self, alias: Option<&str>) -> String {
        let alias = alias.unwrap_or(&self.default_family).to_string();
        self.resolve_family_name(&alias).unwrap_or_else(|| {
            self.warn_once(format!(
                "font `{}` is not loaded, using `{DEFAULT_FONT_FAMILY}` instead",
                alias.trim()
            ));
            DEFAULT_FONT_FAMILY.to_string()
        })
    }

    /// Drops the shaped words and glyphs that no recent render has used.
    pub(crate) fn end_render(&mut self) {
        self.system.shape_run_cache.trim(RENDER_CACHE_LIMIT);
        self.glyph_paths.end_render(RENDER_CACHE_LIMIT);
        self.bitmap_glyphs.end_render(RENDER_CACHE_LIMIT);
        self.color_glyphs.end_render(RENDER_CACHE_LIMIT);
    }

    /// Drops the cached shaped words and glyphs.
    pub(crate) fn clear_caches(&mut self) {
        self.system.shape_run_cache = ShapeRunCache::default();
        self.glyph_paths.clear();
        self.bitmap_glyphs.clear();
        self.color_glyphs.clear();
    }

    /// Returns `true` if a font is loaded.
    pub(crate) fn check_fonts_loaded(&self) -> bool {
        if !self.system.db().is_empty() {
            return true;
        }

        self.warn_once(String::from("no fonts loaded, skipping text"));
        false
    }

    /// Logs a warning once.
    pub(crate) fn warn_once(&self, msg: String) {
        let mut warnings = self.warnings.lock();

        if !warnings.contains(&msg) {
            warn!("{msg}");
            warnings.insert(msg);
        }
    }

    /// Resolves a font family alias into a concrete family name.
    ///
    /// Returns `None` if the alias cannot be resolved.
    fn resolve_family_name(&mut self, alias: &str) -> Option<String> {
        let alias = alias.trim();
        let lower = alias.to_ascii_lowercase();

        if matches!(
            lower.as_str(),
            "sans-serif" | "serif" | "mono" | "monospace"
        ) {
            return Some(lower);
        }

        if let Some(name) = self.alias_cache.get(alias) {
            return Some(name.clone());
        }

        let id = self.aliases.get(alias)?.first()?;
        let face = self.system.db().face(*id)?;
        let (name, _) = face.families.first()?;
        self.alias_cache.insert(alias.to_string(), name.clone());

        Some(name.to_owned())
    }
}

/// weights at which variable fonts are registered
const INSTANCE_WEIGHTS: [u16; 9] = [100, 200, 300, 400, 500, 600, 700, 800, 900];

/// Registers a variable font face at every weight of [`INSTANCE_WEIGHTS`].
///
/// # Note
/// `cosmic_text` registers a variable font face at its default weight only.
///
/// Returns the IDs of the added faces.
fn add_weight_instances(db: &mut Database, id: ID) -> Vec<ID> {
    let Some(face) = db.face(id).cloned() else {
        return Vec::new();
    };
    let axis = db
        .with_face_data(id, |data, idx| {
            FontRef::from_index(data, idx as usize)?
                .variations()
                .find(|axis| axis.tag() == tag_from_bytes(b"wght"))
                .map(|axis| (axis.min_value(), axis.max_value()))
        })
        .flatten();

    let Some((min, max)) = axis else {
        return Vec::new();
    };

    let mut ids = Vec::new();

    for weight in INSTANCE_WEIGHTS {
        let is_supported = (min..=max).contains(&f32::from(weight));

        if is_supported && weight != face.weight.0 {
            ids.push(db.push_face_info(FaceInfo {
                weight: Weight(weight),
                ..face.clone()
            }));
        }
    }

    ids
}

/// Selects the loaded weight for a given requested weight.
///
/// # See
/// Follows the [CSS font matching algorithm](https://www.w3.org/TR/css-fonts-4/#font-style-matching).
///
/// Returns `None` if no weight is available.
fn closest_weight(available: &[u16], desired: u16) -> Option<u16> {
    if available.contains(&desired) {
        return Some(desired);
    }

    let weights = available.iter().copied();
    let lighter = weights.clone().filter(|&weight| weight < desired).max();
    let heavier = weights.filter(|&weight| weight > desired).min();

    match desired {
        0..400 => lighter.or(heavier),
        // weights up to 500 first; then lighter weights and then heavier ones
        400..=500 => heavier
            .filter(|&weight| weight <= 500)
            .or(lighter)
            .or(heavier),
        _ => heavier.or(lighter),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INCONSOLATA: &[u8] = include_bytes!("../../tests/fixtures/Inconsolata.ttf");

    #[test]
    fn new_registries_are_empty() {
        assert!(FontRegistry::new().system.db().is_empty());
        assert!(FontRegistry::default().system.db().is_empty());
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn system_fonts_are_loaded_once() {
        let registry = FontRegistry::new().load_system_fonts();
        let faces = registry.system.db().len();
        let registry = registry.load_system_fonts();
        assert_eq!(registry.system.db().len(), faces);
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn loading_system_fonts_keeps_aliases() {
        let mut registry = FontRegistry::new()
            .load_font("code", INCONSOLATA)
            .load_system_fonts();

        assert_eq!(
            registry.resolve_family_name("code").as_deref(),
            Some("Inconsolata")
        );
    }

    #[test]
    fn resolves_the_default_family_alias() {
        let mut registry = FontRegistry::new()
            .load_font("body", INCONSOLATA)
            .default_family("body");

        assert_eq!(registry.resolve_text_family(None), "Inconsolata");
        assert_eq!(registry.resolve_text_family(Some("body")), "Inconsolata");
        assert_eq!(registry.resolve_text_family(Some("monospace")), "monospace");
        assert!(registry.warnings.lock().is_empty());
    }

    #[test]
    fn warns_for_missing_families() {
        let mut registry = FontRegistry::new();

        assert_eq!(
            registry.resolve_text_family(Some("test")),
            DEFAULT_FONT_FAMILY
        );
        assert_eq!(
            registry.resolve_text_family(Some("test")),
            DEFAULT_FONT_FAMILY
        );
        assert!(!registry.check_fonts_loaded());
        assert!(!registry.check_fonts_loaded());
        assert_eq!(registry.warnings.lock().len(), 2);
    }

    #[test]
    fn clones_keep_fonts_and_aliases() {
        let registry = FontRegistry::new()
            .load_font("body", INCONSOLATA)
            .default_family("body");
        let mut clone = registry.clone();

        assert_eq!(clone.system.db().len(), registry.system.db().len());
        assert_eq!(clone.aliases, registry.aliases);
        assert_eq!(clone.resolve_text_family(None), "Inconsolata");
    }

    #[test]
    fn clones_share_warnings() {
        let registry = FontRegistry::new();
        let clone = registry.clone();

        assert!(!registry.check_fonts_loaded());
        assert!(!clone.check_fonts_loaded());
        assert_eq!(registry.warnings.lock().len(), 1);
    }

    #[test]
    fn matches_weights_like_css() {
        assert_eq!(closest_weight(&[], 400), None);
        assert_eq!(closest_weight(&[300, 400, 700], 400), Some(400));
        assert_eq!(closest_weight(&[300, 500, 700], 400), Some(500));
        assert_eq!(closest_weight(&[300, 600], 400), Some(300));
        assert_eq!(closest_weight(&[600, 900], 450), Some(600));
        assert_eq!(closest_weight(&[200, 500], 300), Some(200));
        assert_eq!(closest_weight(&[500, 700], 300), Some(500));
        assert_eq!(closest_weight(&[500, 800], 600), Some(800));
        assert_eq!(closest_weight(&[400, 500], 600), Some(500));
    }

    #[test]
    fn registers_variable_fonts_at_every_weight() {
        // inconsolata has a weight axis from 200 to 900
        let registry = FontRegistry::new().load_font("code", INCONSOLATA);
        let mut weights = registry
            .system
            .db()
            .faces()
            .map(|face| face.weight.0)
            .collect::<Vec<_>>();
        weights.sort_unstable(); // we dont need to maintain original order

        assert_eq!(weights, [200, 300, 400, 500, 600, 700, 800, 900]);
        assert_eq!(registry.aliases["code"].len(), 8);
    }

    #[test]
    fn matches_weights_of_loaded_families() {
        let mut registry = FontRegistry::new().load_font("code", INCONSOLATA);
        let mut matched = |family, weight| registry.match_weight(family, Style::Normal, weight);
        assert_eq!(matched("Inconsolata", 700), 700);
        assert_eq!(matched("Inconsolata", 100), 200);
        assert_eq!(matched("Inconsolata", 450), 500);
        assert_eq!(matched("Unknown", 450), 450);
    }

    #[test]
    fn matches_the_style_before_the_weight() {
        let mut registry = FontRegistry::new().load_font("code", INCONSOLATA);
        let db = registry.system.db_mut();
        let face = db.faces().next().unwrap().clone();
        let families = vec![("test".to_string(), face.families[0].1)];

        for (style, weight) in [(Style::Normal, 400), (Style::Italic, 700)] {
            db.push_face_info(FaceInfo {
                families: families.clone(),
                style,
                weight: Weight(weight),
                ..face.clone()
            });
        }

        assert_eq!(registry.match_weight("test", Style::Normal, 700), 400);
        assert_eq!(registry.match_weight("test", Style::Italic, 400), 700);
        assert_eq!(registry.match_weight("test", Style::Oblique, 400), 700);
    }
}
