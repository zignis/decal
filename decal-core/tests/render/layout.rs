use crate::{
    rasterize,
    vectorize,
};
use decal::prelude::*;

/// Returns a 20x10px block placed absolute.
fn absolute() -> Block {
    Block::new()
        .size((20, 10))
        .background(Color::rgb(255, 0, 0))
        .position(Position::Absolute)
}

/// Returns the position of `child` in a 200x100px container with another child
/// in its flow.
fn position_in<T>(container: T, child: Block) -> (u32, u32)
where
    T: Dimensions + Padding + Border,
{
    let container = container.size((200, 100)).padding(10).border_width(3);
    let mut scene = Scene::new(container.finish());

    for child in [Block::new().size((30, 20)), child] {
        scene.append_child(scene.root_id(), child.finish());
    }

    let pixmap = rasterize(&scene);
    let idx = pixmap
        .pixels()
        .iter()
        .position(|pixel| pixel.red() == 255)
        .unwrap() as u32;

    (idx % pixmap.width(), idx / pixmap.width())
}

#[test]
fn positions_absolute_nodes_in_blocks() {
    let align = |value| position_in(Block::new(), absolute().align_self(value));
    assert_eq!(position_in(Block::new(), absolute()), (13, 33));
    assert_eq!(align(AlignSelf::Center), (13, 28));
    assert_eq!(align(AlignSelf::End), (13, 23));
}

#[test]
fn positions_absolute_nodes_with_auto_margins() {
    let child = absolute().margin_x(Length::auto()).margin_y(3);
    assert_eq!(position_in(Row::new(), child), (13, 16));
}

#[test]
#[cfg(feature = "grid")]
fn positions_absolute_nodes_in_grid_areas() {
    use decal::grid::*;

    let position = |child| {
        let grid = Grid::new()
            .grid_template_columns(vec![length(60.0), length(80.0)])
            .grid_template_rows(vec![length(30.0), length(20.0)])
            .gap(4);
        position_in(grid, child)
    };
    let second = || Line {
        start: line(2),
        end: line(3),
    };

    assert_eq!(position(absolute().grid_column(second())), (77, 3));
    assert_eq!(
        position(
            absolute()
                .grid_row(second())
                .grid_column(second())
                .justify_self(JustifySelf::Center)
        ),
        (107, 47)
    );
}

#[test]
fn keeps_margins_of_nested_blocks() {
    let scene = decal! {
        Row {
            Block {
                Block {}.size(64).margin((8, 24))
            }
        }
    };
    let (_, size) = vectorize(&scene);

    assert_eq!((size.width(), size.height()), (112.0, 80.0));
}

#[test]
#[cfg(feature = "grid")]
fn places_empty_spans_in_one_track() {
    use decal::grid::span;

    let svg = |tracks: u16| {
        let mut scene = Scene::new(Grid::new().size((20, 20)).finish());
        let child = Block::new()
            .size((10, 10))
            .background(Color::rgb(255, 0, 0))
            .grid_row(span(tracks))
            .grid_column(span(tracks));
        scene.append_child(scene.root_id(), child.finish());

        let (svg, _) = vectorize(&scene);
        svg
    };

    assert_eq!(svg(0), svg(1));
}
