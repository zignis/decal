use crate::{
    case::Case,
    nodes::node,
};
use decal::prelude::*;

pub fn cases() -> Vec<Case> {
    [border_styles(), cross_origins(), blend_modes()]
        .into_iter()
        .flatten()
        .collect()
}

fn border_styles() -> Vec<Case> {
    cases!(node {
        BorderStyle::Solid: Block::new().border_style(BorderStyle::Solid),
            { "type": "block", "border_style": "solid" } => { "type": "block" };
        BorderStyle::Dashed: Block::new().border_style(BorderStyle::Dashed),
            { "type": "block", "border_style": "dashed" };
        BorderStyle::Dotted: Block::new().border_style(BorderStyle::Dotted),
            { "type": "block", "border_style": "dotted" };
        BorderStyle::Double: Block::new().border_style(BorderStyle::Double),
            { "type": "block", "border_style": "double" };
    })
}

fn cross_origins() -> Vec<Case> {
    cases!(node {
        CrossOrigin::Anonymous: Image::new("", 1.0, 1.0).cross_origin(CrossOrigin::Anonymous),
            { "type": "image", "source": "", "width": 1, "height": 1, "cross_origin": "anonymous" };
        CrossOrigin::UseCredentials:
            Image::new("", 1.0, 1.0).cross_origin(CrossOrigin::UseCredentials),
            {
                "type": "image",
                "source": "",
                "width": 1,
                "height": 1,
                "cross_origin": "use_credentials",
            };
    })
}

fn blend_modes() -> Vec<Case> {
    cases!(node {
        BlendMode::Normal: Block::new().blend_mode(BlendMode::Normal),
            { "type": "block", "blend_mode": "normal" } => { "type": "block" };
        BlendMode::Darken: Block::new().blend_mode(BlendMode::Darken),
            { "type": "block", "blend_mode": "darken" };
        BlendMode::Multiply: Block::new().blend_mode(BlendMode::Multiply),
            { "type": "block", "blend_mode": "multiply" };
        BlendMode::ColorBurn: Block::new().blend_mode(BlendMode::ColorBurn),
            { "type": "block", "blend_mode": "color_burn" };
        BlendMode::Lighten: Block::new().blend_mode(BlendMode::Lighten),
            { "type": "block", "blend_mode": "lighten" };
        BlendMode::Screen: Block::new().blend_mode(BlendMode::Screen),
            { "type": "block", "blend_mode": "screen" };
        BlendMode::ColorDodge: Block::new().blend_mode(BlendMode::ColorDodge),
            { "type": "block", "blend_mode": "color_dodge" };
        BlendMode::Overlay: Block::new().blend_mode(BlendMode::Overlay),
            { "type": "block", "blend_mode": "overlay" };
        BlendMode::SoftLight: Block::new().blend_mode(BlendMode::SoftLight),
            { "type": "block", "blend_mode": "soft_light" };
        BlendMode::HardLight: Block::new().blend_mode(BlendMode::HardLight),
            { "type": "block", "blend_mode": "hard_light" };
        BlendMode::Difference: Block::new().blend_mode(BlendMode::Difference),
            { "type": "block", "blend_mode": "difference" };
        BlendMode::Exclusion: Block::new().blend_mode(BlendMode::Exclusion),
            { "type": "block", "blend_mode": "exclusion" };
        BlendMode::Hue: Block::new().blend_mode(BlendMode::Hue),
            { "type": "block", "blend_mode": "hue" };
        BlendMode::Saturation: Block::new().blend_mode(BlendMode::Saturation),
            { "type": "block", "blend_mode": "saturation" };
        BlendMode::Color: Block::new().blend_mode(BlendMode::Color),
            { "type": "block", "blend_mode": "color" };
        BlendMode::Luminosity: Block::new().blend_mode(BlendMode::Luminosity),
            { "type": "block", "blend_mode": "luminosity" };
    })
}
