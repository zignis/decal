use super::{
    ScriptResult,
    convert::{
        FromScript,
        opaque,
    },
    functions,
    methods,
    mismatch,
};
use crate::translate::script_name;
use decal::{
    grid::{
        GridAutoFlow,
        GridTemplateArea,
        Line,
        TemplateTrack,
        TrackSize,
    },
    prelude::*,
};
use rhai::{
    Dynamic,
    Engine,
};

opaque!(FontFeature, Node, NodeId, Scene);

pub(super) fn register(engine: &mut Engine) {
    functions!(engine, Scene { new(root: Node); });
    engine.register_fn("root_id", |scene: &mut Scene| scene.root_id());
    engine.register_fn(
        "append_child",
        |scene: &mut Scene, parent: NodeId, node: Node| scene.append_child(parent, node),
    );
    engine.register_fn(
        "append_scene",
        |scene: &mut Scene, parent: NodeId, child: Dynamic| -> ScriptResult<()> {
            scene.append_scene(parent, Scene::from_script(child)?);
            Ok(())
        },
    );

    functions!(engine, Block { new(); });
    functions!(engine, Column { new(); });
    functions!(engine, Flex { new(direction: FlexDirection); });
    functions!(engine, Grid { new(); });
    functions!(engine, Image { new(source: ImageSource, width: f32, height: f32); });
    functions!(engine, Path { new(data: PathData); });
    functions!(engine, Row { new(); });
    functions!(engine, Text { new(content: Vec<TextSpan>); });

    node::<Block>(engine);
    node::<Column>(engine);
    node::<Flex>(engine);
    node::<Grid>(engine);
    node::<Image>(engine);
    node::<Path>(engine);
    node::<Row>(engine);
    node::<Text>(engine);

    boxed::<Block>(engine);
    boxed::<Column>(engine);
    boxed::<Flex>(engine);
    boxed::<Grid>(engine);
    boxed::<Image>(engine);
    boxed::<Row>(engine);

    container::<Block>(engine);
    container::<Column>(engine);
    container::<Flex>(engine);
    container::<Grid>(engine);
    container::<Row>(engine);

    flex_container::<Block>(engine);
    flex_container::<Column>(engine);
    flex_container::<Flex>(engine);
    flex_container::<Row>(engine);

    grid_container::<Block>(engine);
    grid_container::<Grid>(engine);

    text_style::<Block>(engine);
    text_style::<Column>(engine);
    text_style::<Flex>(engine);
    text_style::<Grid>(engine);
    text_style::<Row>(engine);
    text_style::<Text>(engine);

    methods!(engine, Block {
        display(value: Display);
        flex_direction(value: FlexDirection);
        flex_col();
        flex_row();
    });

    methods!(engine, Text {
        background(value: Vec<PaintLayer>);
        bg(value: Vec<PaintLayer>);
        stencil(value: Vec<PaintLayer>);
        stencil_scope(value: StencilScope);
        stencil_type(value: StencilType);
    });

    methods!(engine, Image { cross_origin(value: Option<CrossOrigin>); });
    methods!(engine, Path {
        fill(value: Paint);
        fill_rule(value: FillRule);
        stroke(value: Paint);
        stroke_width(value: f32);
        stroke_cap(value: StrokeCap);
        stroke_join(value: StrokeJoin);
    });

    text_spans(engine);
    font_features(engine);
}

/// Methods of every node.
fn node<T>(engine: &mut Engine)
where
    T: Dimensions
        + Margin
        + Opacity
        + Positioning
        + Transformation
        + SelfAlignment
        + Visibility
        + FilterEffects
        + Blending
        + Clone
        + 'static,
{
    engine.register_fn("finish", |node: T| node.finish());

    methods!(engine, T {
        size(value: Option<Size<Length>>);
        min_size(value: Option<Size<Length>>);
        max_size(value: Option<Size<Length>>);
        width(value: Option<Length>);
        height(value: Option<Length>);
        min_width(value: Option<Length>);
        min_height(value: Option<Length>);
        max_width(value: Option<Length>);
        max_height(value: Option<Length>);

        margin(value: Option<Rect<Length>>);
        margin_x(value: Option<Size<Length>>);
        margin_y(value: Option<Size<Length>>);
        margin_top(value: Option<Length>);
        margin_right(value: Option<Length>);
        margin_bottom(value: Option<Length>);
        margin_left(value: Option<Length>);

        align_self(value: Option<AlignSelf>);
        justify_self(value: Option<JustifySelf>);
        flex_basis(value: Option<Length>);
        flex_grow(value: Option<f32>);
        flex_shrink(value: Option<f32>);
        grid_row(value: Line);
        grid_column(value: Line);

        position(value: Position);
        transform(value: Option<Transform>);
        opacity(value: f32);
        visible(value: bool);
        hidden(value: bool);
        hide();
        show();
        fx(value: Filter);
        backdrop_fx(value: Filter);
        blend_mode(value: BlendMode);
    });
}

/// Methods of nodes that draw a box.
fn boxed<T>(engine: &mut Engine)
where
    T: AspectRatio + Background + Border + RoundedCorners + Clone + 'static,
{
    methods!(engine, T {
        aspect_ratio(value: Option<f32>);
        aspect_square();
        aspect_three_two();
        aspect_four_three();
        aspect_sixteen_nine();
        aspect_nine_sixteen();

        background(value: Vec<PaintLayer>);
        bg(value: Vec<PaintLayer>);

        border(value: Vec<PaintLayer>);
        border_style(value: BorderStyle);
        border_width(value: Option<Rect<LengthPercentage>>);
        border_x_width(value: Option<Size<LengthPercentage>>);
        border_y_width(value: Option<Size<LengthPercentage>>);
        border_top_width(value: Option<LengthPercentage>);
        border_right_width(value: Option<LengthPercentage>);
        border_bottom_width(value: Option<LengthPercentage>);
        border_left_width(value: Option<LengthPercentage>);

        corner_radius(value: Option<Corner<LengthPercentage>>);
        corner_top_left_radius(value: Option<LengthPercentage>);
        corner_top_right_radius(value: Option<LengthPercentage>);
        corner_bottom_right_radius(value: Option<LengthPercentage>);
        corner_bottom_left_radius(value: Option<LengthPercentage>);
    });
}

/// Methods of nodes with children.
fn container<T>(engine: &mut Engine)
where
    T: Clipping + ContainerAlignment + Gap + Padding + Clone + 'static,
{
    methods!(engine, T {
        overflow(value: Option<Point<Overflow>>);
        overflow_x(value: Option<Overflow>);
        overflow_y(value: Option<Overflow>);
        overflow_hidden();
        overflow_visible();

        align_items(value: Option<AlignItems>);
        align_content(value: Option<AlignContent>);
        justify_content(value: Option<JustifyContent>);

        gap(value: Option<Size<LengthPercentage>>);

        padding(value: Option<Rect<LengthPercentage>>);
        padding_x(value: Option<Size<LengthPercentage>>);
        padding_y(value: Option<Size<LengthPercentage>>);
        padding_top(value: Option<LengthPercentage>);
        padding_right(value: Option<LengthPercentage>);
        padding_bottom(value: Option<LengthPercentage>);
        padding_left(value: Option<LengthPercentage>);
    });
}

fn flex_container<T: FlexContainer + Clone + 'static>(engine: &mut Engine) {
    methods!(engine, T {
        flex_wrap(value: FlexWrap);
        reverse();
        reversed(value: bool);
    });
}

fn grid_container<T: GridContainer + Clone + 'static>(engine: &mut Engine) {
    methods!(engine, T {
        grid_template_rows(value: Vec<TemplateTrack>);
        grid_template_columns(value: Vec<TemplateTrack>);
        grid_template_areas(value: Vec<GridTemplateArea>);
        grid_template_row_names(value: Vec<Vec<String>>);
        grid_template_column_names(value: Vec<Vec<String>>);
        grid_auto_rows(value: Vec<TrackSize>);
        grid_auto_columns(value: Vec<TrackSize>);
        grid_auto_flow(value: GridAutoFlow);
        justify_items(value: Option<JustifyItems>);
    });
}

fn text_style<T: TextStyle + Clone + 'static>(engine: &mut Engine) {
    methods!(engine, T {
        color(value: Paint);
        font_size(value: Option<f32>);
        font_style(value: Option<FontStyle>);
        font_weight(value: Option<FontWeight>);
        line_height(value: Option<f32>);
        letter_spacing(value: Option<f32>);
        font_features(value: Vec<FontFeature>);
        tab_size(value: Option<u16>);
        text_align(value: Option<TextAlign>);
        text_wrap(value: Option<TextWrap>);
        ellipsize(value: Option<Ellipsize>);
    });

    // type of the name is generic
    engine.register_fn(
        "font_family",
        |node: T, value: Dynamic| -> ScriptResult<T> {
            let family = Option::from_script(value)?;
            Ok(node.font_family::<_, String>(family))
        },
    );
}

/// Reads the content of a text node.
impl FromScript for TextSpan {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        match value.try_cast_result() {
            Ok(span) => Ok(span),
            Err(value) if value.is_string() => Ok(value.to_string().into_text_span()),
            Err(value) => Err(mismatch("text", &value)),
        }
    }
}

fn text_spans(engine: &mut Engine) {
    functions!(engine, TextSpan {
        from(content: TextSpan);
        new(content: String);
    });

    methods!(engine, TextSpan {
        color(value: Option<Paint>);
        ellipsize(value: Option<Ellipsize>);
        family(value: Option<String>);
        features(value: Vec<FontFeature>);
        hidden(value: bool);
        letter_spacing(value: Option<f32>);
        line_height(value: Option<f32>);
        size(value: Option<f32>);
        style(value: Option<FontStyle>);
        weight(value: Option<FontWeight>);
    });
}

/// The tag of a feature (a list of bytes in scripts).
fn font_features(engine: &mut Engine) {
    for (name, value) in [("FontFeature::on", 1), ("FontFeature::off", 0)] {
        engine.register_fn(
            script_name(name),
            move |tag: Dynamic| -> ScriptResult<FontFeature> {
                Ok(FontFeature::new(&<[u8; 4]>::from_script(tag)?, value))
            },
        );
    }

    engine.register_fn(
        script_name("FontFeature::new"),
        |tag: Dynamic, value: Dynamic| -> ScriptResult<FontFeature> {
            let tag = <[u8; 4]>::from_script(tag)?;
            Ok(FontFeature::new(&tag, u32::from_script(value)?))
        },
    );
}
