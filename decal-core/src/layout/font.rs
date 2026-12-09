use cosmic_text::{
    FontSystem,
    SwashCache,
    fontdb::{
        Database,
        ID,
        Source,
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
use std::sync::Arc;

pub(crate) const DEFAULT_FONT_FAMILY: &str = "sans-serif";
pub(crate) const BASE_FONT_SIZE: f32 = 16.0;
pub(crate) const BASE_LINE_HEIGHT: f32 = 22.0;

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
/// A new registry contains no fonts by default. Load them with
/// [`FontRegistry::load_font`] or [`FontRegistry::load_system_fonts`] (no
/// WASM). Text is skipped when no font is loaded.
///
/// Cloning a registry copies its fonts into a new font system with its own
/// caches (front data is not cached).
#[derive(Debug, SmartDefault)]
pub struct FontRegistry {
    /// The underlying [`FontSystem`] used for shaping and font lookup.
    #[default(empty_font_system())]
    pub(crate) system: FontSystem,
    /// The mapping from user-defined aliases to loaded font IDs.
    pub(crate) aliases: HashMap<String, Vec<ID>>,
    /// The cache mapping aliases to resolved family names.
    pub(crate) alias_cache: HashMap<String, String>,
    /// The [`SwashCache`] used for rendering glyphs.
    #[default(SwashCache::new())]
    pub(crate) swash_cache: SwashCache,
    /// The default font family.
    #[default(DEFAULT_FONT_FAMILY)]
    pub(crate) default_family: &'static str,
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
            default_family: self.default_family,
            #[cfg(not(target_arch = "wasm32"))]
            system_fonts_loaded: self.system_fonts_loaded,
            warnings: self.warnings.clone(),
        }
    }
}

impl FontRegistry {
    /// Creates a new font registry.
    ///
    /// # Returns
    /// - [`Self`]
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads a font from raw data and associates it with the provided `alias`.
    ///
    /// # Arguments
    /// - `alias`: The alias used to reference the font family.
    /// - `data`: The raw font data.
    ///
    /// # Returns
    /// - [`Self`]
    pub fn load_font<T>(mut self, alias: &str, data: T) -> Self
    where
        T: Into<Vec<u8>>,
    {
        self.append_font(alias, data);
        self
    }

    /// Loads all available system fonts into the registry. Calling this more
    /// than once has no effect.
    ///
    /// # Returns
    /// - [`Self`]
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
        self
    }

    /// Sets the default font family.
    ///
    /// # Arguments
    /// - `alias`: The default font family alias.
    ///
    /// # Returns
    /// - [`Self`]
    pub fn default_family(mut self, alias: &'static str) -> Self {
        self.default_family = alias;
        self
    }

    /// Registers a font in the underlying font database.
    ///
    /// # Arguments
    /// - `alias`: The alias used to reference the font family.
    /// - `data`: The raw font data.
    pub(crate) fn append_font<T>(&mut self, alias: &str, data: T)
    where
        T: Into<Vec<u8>>,
    {
        let source = Source::Binary(Arc::new(data.into()));
        let ids = self.system.db_mut().load_font_source(source);
        self.aliases
            .entry(alias.to_string())
            .or_default()
            .extend_from_slice(&ids);
    }

    /// Resolves the font family used for text, with fallback to
    /// [`DEFAULT_FONT_FAMILY`].
    ///
    /// # Arguments
    /// - `alias`: The optional font family alias of the text.
    ///
    /// # Returns
    /// - The resolved font family name.
    pub(crate) fn resolve_text_family(&mut self, alias: Option<&str>) -> String {
        let alias = alias.unwrap_or(self.default_family);
        self.resolve_family_name(alias).unwrap_or_else(|| {
            self.warn_once(format!(
                "font `{}` is not loaded, using `{DEFAULT_FONT_FAMILY}` instead",
                alias.trim()
            ));
            DEFAULT_FONT_FAMILY.to_string()
        })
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
    ///
    /// # Arguments
    /// - `msg`: The warning message.
    pub(crate) fn warn_once(&self, msg: String) {
        let mut warnings = self.warnings.lock();

        if !warnings.contains(&msg) {
            warn!("{msg}");
            warnings.insert(msg);
        }
    }

    /// Resolves a font family alias into a concrete family name.
    ///
    /// # Arguments
    /// - `alias`: The font family alias to resolve.
    ///
    /// # Returns
    /// - `Some(String)` containing the resolved family name.
    /// - `None` if the alias cannot be resolved.
    pub(crate) fn resolve_family_name(&mut self, alias: &str) -> Option<String> {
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
}
