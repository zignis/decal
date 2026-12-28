use crate::vectorize;
use decal::prelude::*;

#[test]
fn sizes_shadow_filter_region_to_node() {
    let scene = Scene::new(
        Block::new()
            .size((100, 50))
            .background(Color::rgb(255, 255, 255))
            .fx(Filter::drop_shadow(0.0, 4.0, 8.0, Color::rgb(0, 0, 0)))
            .finish(),
    );

    let (svg, _) = vectorize(&scene);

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
