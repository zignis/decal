use super::{
    fonts::{
        monospace_fonts,
        serif_fonts,
    },
    glyph_bounds,
    vectorize_texts,
};
use decal::prelude::*;

#[test]
fn turns_font_features_on_and_off() {
    let vectorize = |features: &[FontFeature]| {
        let text = Text::new("0").font_features(features.iter().copied());
        vectorize_texts(monospace_fonts(), vec![text])
    };
    let slashed_zero = FontFeature::on(b"zero");
    let default = vectorize_texts(monospace_fonts(), vec![Text::new("0")]);

    assert_ne!(vectorize(&[slashed_zero]), default);
    // last one is used
    assert_eq!(
        vectorize(&[slashed_zero, FontFeature::off(b"zero")]),
        default
    );
    // font does not have it
    assert_eq!(vectorize(&[FontFeature::on(b"none")]), default);
}

#[test]
fn inherits_font_features() {
    let vectorize = |text: Text, features: &[FontFeature]| {
        let column = Column::new().font_features(features.iter().copied());
        let mut scene = Scene::new(column.finish());
        scene.append_child(scene.root_id(), text.finish());

        Engine::new(EngineOptions::default().fonts(monospace_fonts()))
            .vectorize(&scene, &VectorizeOptions::default())
            .unwrap()
            .0
    };
    let slashed_zero = [FontFeature::on(b"zero")];
    let default = vectorize(Text::new("0 0"), &[]);
    let slashed = vectorize(Text::new("0 0").font_features(slashed_zero), &[]);
    let mixed = text! { "0 ", ("0", { features: slashed_zero }) };

    assert_eq!(vectorize(Text::new("0 0"), &slashed_zero), slashed);
    assert_eq!(
        vectorize(Text::new("0 0").font_features([]), &slashed_zero),
        default
    );

    let mixed = vectorize(Text::new(mixed), &[]);
    assert_ne!(mixed, default);
    assert_ne!(mixed, slashed);
}

#[test]
fn keeps_ligatures_with_letter_spacing() {
    let width = |text: Text| glyph_bounds(serif_fonts(), text.font_size(20.0)).width();
    let ligature = width(Text::new("fi"));
    let spaced = Text::new("fi").letter_spacing(1.0);

    assert_eq!(width(spaced.clone()), ligature);

    let separate = width(spaced.font_features([FontFeature::off(b"liga")]));
    assert!(separate > ligature + 20.0, "{separate} {ligature}");
}
