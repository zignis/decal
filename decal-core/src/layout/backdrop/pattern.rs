use super::plan::Plan;
use crate::{
    filters::FilterRegion,
    layout::{
        LaidOutNode,
        RenderContext,
    },
    primitives::{
        Pattern,
        PatternUnits,
        write_matrix,
    },
    svg::{
        Iri,
        ResourceIri,
        write_use,
    },
    utils::ElementWriter,
};
use std::fmt::Write;

/// The columns and rows of the mirrored copies in a ring around a node.
const RING: [i32; 3] = [-1, 0, 1];

/// The columns and rows of the mirrored copies repeated by a pattern.
const BLOCK: [i32; 2] = [-1, 0];

/// Builds the pattern filling the backdrop layer of a node.
///
/// Returns the IRI of the pattern.
pub(super) fn backdrop_pattern<T>(
    ctx: &mut RenderContext<T>,
    node: &LaidOutNode,
    plan: &Plan,
    source: Iri,
) -> Result<Iri, std::fmt::Error>
where
    T: Write,
{
    let region = plan.region;
    let filter = node
        .node
        .visual
        .backdrop_filter
        .with_user_region(FilterRegion::user_space(
            region.x(),
            region.y(),
            region.width(),
            region.height(),
        ));
    let filter_iri = filter.iri();
    let mut content = String::new();

    // content of a pattern starts at the origin of its tile
    ElementWriter::new(&mut content, "g")?
        .write(|out| {
            write_matrix(
                out,
                usvg::Transform::from_translate(-region.x(), -region.y()),
            )
        })?
        .attr("filter", (filter_iri.url(),))?
        .content(|out| write_filter_input(out, ctx, node, plan, source))?
        .close()?;

    let pattern = tile_pattern(
        content,
        region.x(),
        region.y(),
        region.width(),
        region.height(),
    );
    let iri = pattern.iri();

    ctx.add_resource(filter.into());
    ctx.add_resource(pattern.into());

    Ok(iri)
}

/// Writes the input of a backdrop filter.
fn write_filter_input<T, W>(
    out: &mut T,
    ctx: &mut RenderContext<W>,
    node: &LaidOutNode,
    plan: &Plan,
    source: Iri,
) -> std::fmt::Result
where
    T: Write,
    W: Write,
{
    if !plan.mirror {
        return write_use(out, source, usvg::Transform::identity());
    }

    let taffy::Size { width, height } = node.layout.size;
    let region = plan.region;

    // margins up to the size of the node are covered by a ring of copies
    if region.left() >= -width
        && region.top() >= -height
        && region.right() <= 2.0 * width
        && region.bottom() <= 2.0 * height
    {
        return write_mirrored(out, source, width, height, &RING);
    }

    // wider margins are covered by a pattern repeating a block of copies
    let mut content = String::new();

    ElementWriter::new(&mut content, "g")?
        .write(|out| write_matrix(out, usvg::Transform::from_translate(width, height)))?
        .content(|out| write_mirrored(out, source, width, height, &BLOCK))?
        .close()?;

    let block = tile_pattern(content, -width, -height, 2.0 * width, 2.0 * height);

    ElementWriter::new(out, "rect")?
        .attrs([
            ("x", region.x()),
            ("y", region.y()),
            ("width", region.width()),
            ("height", region.height()),
        ])?
        .attr("fill", (block.iri().url(),))?
        .close()?;

    ctx.add_resource(block.into());

    Ok(())
}

/// Writes copies of the source of a backdrop at the given columns and rows.
fn write_mirrored<T>(
    out: &mut T,
    source: Iri,
    width: f32,
    height: f32,
    indices: &[i32],
) -> std::fmt::Result
where
    T: Write,
{
    for &row in indices {
        let (sy, ty) = copy_placement(row, height);

        for &column in indices {
            let (sx, tx) = copy_placement(column, width);
            write_use(
                out,
                source,
                usvg::Transform::from_row(sx, 0.0, 0.0, sy, tx, ty),
            )?;
        }
    }

    Ok(())
}

/// Returns the scale and translation placing the copy with the given index
/// along an axis. Copy `i` covers `i * size` to `(i + 1) * size`.
fn copy_placement(idx: i32, size: f32) -> (f32, f32) {
    if idx % 2 == 0 {
        (1.0, idx as f32 * size)
    } else {
        (-1.0, (idx + 1) as f32 * size)
    }
}

/// Creates a pattern with a tile at the given position in user space units.
fn tile_pattern(content: String, x: f32, y: f32, width: f32, height: f32) -> Pattern {
    Pattern::new(content)
        .pattern_units(PatternUnits::UserSpaceOnUse)
        .x(x)
        .y(y)
        .width(width)
        .height(height)
}
