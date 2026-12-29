use decal::prelude::*;
use serde_json::Value;
use std::collections::{
    BTreeSet,
    HashMap,
};

/// Fonts and images of a scene.
#[derive(Debug, Default)]
pub struct Files {
    pub families: BTreeSet<String>,
    pub weights: BTreeSet<u16>,
    pub italic: bool,
    /// Images that are not loaded.
    pub missing_images: BTreeSet<String>,
}

impl Files {
    /// Collects the files from the JSON of a scene and replaces the URLs of
    /// loaded images with their data.
    ///
    /// `images` are data URLs by the URL or the name of the image.
    pub fn collect(&mut self, json: &mut Value, images: &HashMap<String, String>) {
        match json {
            Value::Array(values) => {
                for value in values {
                    self.collect(value, images);
                }
            }

            Value::Object(object) => {
                for (key, value) in object {
                    self.collect_property(key, value, images);
                }
            }

            _ => {}
        }
    }

    fn collect_property(&mut self, key: &str, value: &mut Value, images: &HashMap<String, String>) {
        match (key, value) {
            ("font_family" | "family", Value::String(family)) => {
                self.families.insert(family.clone());
            }
            ("font_weight" | "weight", weight) => {
                self.weights.extend(weight_number(weight));
            }
            ("font_style" | "style", Value::String(style)) => {
                self.italic |= style != "normal";
            }
            ("source" | "href", Value::String(url)) => {
                if let Some(data_url) = images.get(url) {
                    url.clone_from(data_url);
                } else if !url.starts_with("data:") {
                    self.missing_images.insert(url.clone());
                }
            }
            (_, value) => self.collect(value, images),
        }
    }
}

fn weight_number(json: &Value) -> Option<u16> {
    Some(match serde_json::from_value(json.clone()).ok()? {
        FontWeight::Thin => 100,
        FontWeight::ExtraLight => 200,
        FontWeight::Light => 300,
        FontWeight::Normal => 400,
        FontWeight::Medium => 500,
        FontWeight::SemiBold => 600,
        FontWeight::Bold => 700,
        FontWeight::ExtraBold => 800,
        FontWeight::Black => 900,
        FontWeight::Value(weight) => weight,
    })
}
