use decal::prelude::*;

/// Returns the attrs of the debug outlines of a scene.
fn outlines(scene: &Scene, options: VectorizeOptions) -> Vec<String> {
    let (svg, _) = Engine::new(EngineOptions::default())
        .vectorize(scene, &options.debug(true))
        .unwrap();

    svg.split("<rect")
        .skip(1)
        .map(|rect| rect.split("/>").next().unwrap().trim().to_owned())
        .filter(|rect| rect.contains("stroke"))
        .collect()
}

#[test]
fn outlines_every_node_once() {
    let mut scene = Scene::new(Block::new().size((50, 40)).finish());

    for child in [
        Block::new().size((30, 20)).finish(),
        // draws the previous block again
        Block::new()
            .size((20, 10))
            .backdrop_fx(Filter::blur(2.0))
            .finish(),
        Text::new("").size((10, 5)).finish(),
        Block::new().size((5, 5)).hidden(true).finish(),
        Block::new()
            .size((5, 5))
            .transform(Transform::new().scale(0.0))
            .finish(),
    ] {
        scene.append_child(scene.root_id(), child);
    }

    assert_eq!(
        outlines(&scene, VectorizeOptions::default()),
        [
            format!(
                r#"width="50" height="40" fill="none" stroke="{DEFAULT_DEBUG_BLOCK_OUTLINE_COLOR}""#
            ),
            format!(
                r#"width="30" height="20" fill="none" stroke="{DEFAULT_DEBUG_BLOCK_OUTLINE_COLOR}""#
            ),
            format!(
                r#"width="20" height="10" fill="none" stroke="{DEFAULT_DEBUG_BLOCK_OUTLINE_COLOR}" transform="matrix(1 0 0 1 0 20)""#
            ),
            format!(
                r#"width="10" height="5" fill="none" stroke="{DEFAULT_DEBUG_TEXT_OUTLINE_COLOR}" transform="matrix(1 0 0 1 0 30)""#
            ),
        ]
    );
}

#[test]
fn draws_outlines_above_the_scene() {
    let mut scene = Scene::new(Block::new().size((50, 40)).padding(5).finish());
    let parent = scene.append_child(
        scene.root_id(),
        Block::new()
            .size((20, 20))
            .overflow_hidden()
            .opacity(0.5)
            .fx(Filter::blur(2.0))
            .transform(Transform::new().scale(2.0))
            .finish(),
    );
    scene.append_child(parent, Block::new().size((30, 10)).finish());

    let vectorize = |debug| {
        let options = VectorizeOptions::default().debug(debug);
        let mut engine = Engine::new(EngineOptions::default());
        engine.vectorize(&scene, &options).unwrap().0
    };

    // transforms include those of the parents
    let outlines = [
        format!(r#"<rect width="50" height="40" fill="none" stroke="{DEFAULT_DEBUG_BLOCK_OUTLINE_COLOR}" />"#),
        format!(r#"<rect width="20" height="20" fill="none" stroke="{DEFAULT_DEBUG_BLOCK_OUTLINE_COLOR}" transform="matrix(2 0 0 2 -5 -5)" />"#),
        format!(r#"<rect width="30" height="10" fill="none" stroke="{DEFAULT_DEBUG_BLOCK_OUTLINE_COLOR}" transform="matrix(2 0 0 2 -5 -5)" />"#),
    ]
    .concat();
    let svg = vectorize(true);

    assert!(svg.contains(&format!("{outlines}<defs>")), "{svg}");
    assert_eq!(svg.replace(&outlines, ""), vectorize(false));
}

#[test]
fn draws_outlines_using_custom_colors() {
    let color = Color::rgb(255, 0, 0);
    let text_color = Color::rgba(0, 0, 255, 0.2);
    let mut scene = Scene::new(Block::new().size((50, 40)).finish());
    scene.append_child(scene.root_id(), Text::new("").size((10, 5)).finish());

    let options = VectorizeOptions::default()
        .debug_block_outline_color(color)
        .debug_text_outline_color(text_color);

    assert_eq!(
        outlines(&scene, options),
        [
            format!(r#"width="50" height="40" fill="none" stroke="{color}""#),
            format!(r#"width="10" height="5" fill="none" stroke="{text_color}""#),
        ]
    );
}
