use super::PaintInner;
use crate::{
    layout::RenderContext,
    macros::{
        nf32,
        properties,
    },
    primitives::{
        BlendMode,
        Paint,
    },
    svg::{
        IntoResources,
        Path,
        Resource,
        ResourceIri,
        Shape,
    },
    utils::{
        ElementWriter,
        Initialized,
        IsDefault,
    },
};
use smart_default::SmartDefault;
use std::fmt::Write;
use strict_num::NormalizedF32;

/// The paint layer with blending and opacity.
#[derive(Debug, Clone, Eq, PartialEq, SmartDefault)]
pub struct PaintLayer {
    paint: Paint,
    blend_mode: BlendMode,
    #[default(NormalizedF32::ONE)]
    opacity: NormalizedF32,
}

properties!(PaintLayer requires ["paint"] {
    /// The paint.
    "paint" => [paint],
    /// How the paint is blended with the layers below it.
    "blend_mode" => [blend_mode],
    /// The opacity of the paint.
    "opacity" => [opacity] as Number,
});

impl PaintLayer {
    /// Sets the blending mode for the layer.
    pub fn blend_mode(mut self, blend_mode: BlendMode) -> Self {
        self.blend_mode = blend_mode;
        self
    }

    /// Sets the opacity for the layer.
    ///
    /// `0.0` is fully transparent and `1.0` is fully opaque.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = nf32!(opacity);
        self
    }

    /// Returns `true` if this layer has no visible paint.
    fn is_none(&self) -> bool {
        self.paint.is_none()
    }

    /// Writes the fill, opacity and blend mode attributes of the layer.
    fn write_fill<'a, W>(
        &self,
        element: ElementWriter<'a, W, Initialized>,
    ) -> Result<ElementWriter<'a, W, Initialized>, std::fmt::Error>
    where
        W: Write,
    {
        let has_opacity = self.opacity != NormalizedF32::ONE;
        let has_blend_mode = !self.blend_mode.is_default();
        let blend_style = format_args!("mix-blend-mode:{}", self.blend_mode);

        element
            .attr("fill", (&self.paint,))?
            .attr_if("fill-opacity", self.opacity, has_opacity)?
            .attr_if("style", (blend_style,), has_blend_mode)
    }
}

impl<T> From<T> for PaintLayer
where
    T: Into<Paint>,
{
    #[inline]
    fn from(value: T) -> Self {
        Self {
            paint: value.into(),
            ..Default::default()
        }
    }
}

/// The stack of paint layers rendered in order.
#[derive(Debug, Clone, Eq, PartialEq, Default)]
pub struct PaintStack(Vec<PaintLayer>);

impl PaintStack {
    /// Creates a paint stack from an iterator of paint layers.
    pub(crate) fn new<I, T>(layers: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<PaintLayer>,
    {
        Self(layers.into_iter().map(Into::into).collect())
    }

    /// Returns `true` if the paint stack produces no visible output.
    pub(crate) fn is_none(&self) -> bool {
        self.0.is_empty() || (self.0.len() == 1 && self.0[0].is_none())
    }

    /// Returns `true` if every layer is a plain color.
    pub(crate) fn has_only_colors(&self) -> bool {
        self.0
            .iter()
            .all(|layer| matches!(layer.paint.0, PaintInner::Color(_) | PaintInner::None))
    }

    /// Returns `true` if this layer of the stack fully covers the content below
    /// it.
    pub(crate) fn is_opaque(&self) -> bool {
        self.0.iter().any(|layer| {
            layer.opacity == NormalizedF32::ONE
                && layer.blend_mode.is_default()
                && matches!(layer.paint.0, PaintInner::Color(color) if color.is_opaque())
        })
    }

    /// Returns `true` if the paint stack requires isolated blending.
    ///
    /// # Note
    /// Isolation is needed when any layer uses a non-default [`BlendMode`] to
    /// ensure that blending is evaluated within the stack rather than against
    /// previously rendered content.
    fn needs_isolation(&self) -> bool {
        self.0.iter().any(|x| !x.blend_mode.is_default())
    }

    /// Renders the paint stack into the provided render context.
    ///
    /// - `shape` is the shape filled by every layer
    /// - `visit_layer` and `visit_group` allows to add attributes to each layer
    ///   and to the group around them
    pub(crate) fn render<W, S, L, G>(
        &self,
        ctx: &mut RenderContext<W>,
        shape: &S,
        visit_layer: L,
        visit_group: G,
    ) -> std::fmt::Result
    where
        W: Write,
        S: Shape,
        L: Fn(
            ElementWriter<W, Initialized>,
            bool,
        ) -> Result<ElementWriter<W, Initialized>, std::fmt::Error>,
        G: Fn(
            ElementWriter<W, Initialized>,
        ) -> Result<ElementWriter<W, Initialized>, std::fmt::Error>,
    {
        if self.is_none() {
            return Ok(());
        }

        let layers = &self.0;
        let render_layer = |element: ElementWriter<W, Initialized>, layer: &PaintLayer, cached| {
            visit_layer(layer.write_fill(element)?, cached)?.close()
        };

        if layers.len() == 1 {
            let element = ElementWriter::new(ctx.out, "path")?
                .write_attr("d", |out| shape.write_path(out))?;
            return render_layer(element, &layers[0], false);
        }

        let path = Path::build(|out| shape.write_path(out))?;
        let iri = path.iri();
        let href = format_args!("#{iri}");
        ctx.add_resource(path.into());

        let group = ElementWriter::new(ctx.out, "g")?.attr_if(
            "style",
            "isolation:isolate",
            self.needs_isolation(),
        )?;

        visit_group(group)?
            .content(|out| {
                for layer in layers {
                    let element = ElementWriter::new(out, "use")?.attr("href", (href,))?;
                    render_layer(element, layer, true)?;
                }

                Ok(())
            })?
            .close()?;

        Ok(())
    }
}

impl IntoResources for PaintStack {
    fn into_resources(self) -> Vec<Resource> {
        self.0
            .into_iter()
            .flat_map(|x| x.paint.into_resources())
            .collect()
    }
}

#[cfg(feature = "serde")]
mod json {
    use super::{
        PaintLayer,
        PaintStack,
    };
    use crate::{
        json::{
            FromJson,
            List,
            impl_deserialize,
            read_object,
            read_type,
            schema::impl_schema,
            write_list,
            write_typed_object,
        },
        primitives::{
            Paint,
            fill::paint::{
                LAYER,
                LAYER_TYPES,
                read_paint,
            },
        },
        utils::IsDefault,
    };
    use serde::{
        Deserialize,
        Deserializer,
        Serialize,
        Serializer,
        de::MapAccess,
    };
    use strict_num::NormalizedF32;

    /// A layer is just its paint unless it is blended.
    impl Serialize for PaintLayer {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            if self.blend_mode.is_default() && self.opacity == NormalizedF32::ONE {
                self.paint.serialize(serializer)
            } else {
                write_typed_object(LAYER, self, serializer)
            }
        }
    }

    impl_deserialize!([] PaintLayer);

    impl FromJson for PaintLayer {
        const EXPECTED: &'static str = Paint::EXPECTED;

        fn from_text(text: &str) -> Option<Self> {
            Paint::from_text(text).map(Self::from)
        }

        fn from_object<'de, A>(object: A) -> Result<Self, A::Error>
        where
            A: MapAccess<'de>,
        {
            let (name, entries, keys) = read_type(object)?;

            if name == LAYER {
                read_object(LAYER, Self::default(), entries, keys)
            } else {
                read_paint(&name, LAYER_TYPES, entries, keys).map(Self::from)
            }
        }
    }

    impl_schema!("PaintLayer" [] PaintLayer, |generator| json_schema!({
        "anyOf": [
            generator.subschema_for::<Paint>(),
            typed_object_schema("Layer", LAYER, &Self::default(), generator),
        ],
    }));

    impl Serialize for PaintStack {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            write_list(&self.0, serializer)
        }
    }

    impl<'de> Deserialize<'de> for PaintStack {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            let List(layers) = List::<PaintLayer>::deserialize(deserializer)?;
            Ok(Self::new(layers))
        }
    }

    impl_schema!(inline [] PaintStack, |generator| {
        generator.subschema_for::<List<PaintLayer>>()
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        primitives::Color,
        test_utils::{
            assert_xml,
            render_test,
        },
    };

    /// A shape with the given path data.
    struct Data(&'static str);

    impl Shape for Data {
        fn write_path<T>(&self, out: &mut T) -> std::fmt::Result
        where
            T: Write,
        {
            out.write_str(self.0)
        }
    }

    #[test]
    fn paint_layer_defaults_to_none() {
        let layer = PaintLayer::default();
        assert!(layer.is_none());
        assert_eq!(layer.opacity, NormalizedF32::ONE);
        assert!(layer.blend_mode.is_default());
    }

    #[test]
    fn paint_layer_with_blend_and_opacity() {
        let layer = PaintLayer::from(Color::rgb(0, 0, 0))
            .blend_mode(BlendMode::Multiply)
            .opacity(0.5);

        assert_eq!(layer.opacity.get(), 0.5);
        assert_eq!(layer.blend_mode, BlendMode::Multiply);
    }

    //

    #[test]
    fn paint_stack_defaults_to_none() {
        assert!(PaintStack::default().is_none());
    }

    #[test]
    fn single_none_layer_is_none() {
        assert!(PaintStack::new([Paint::none()]).is_none());
    }

    #[test]
    fn renders_single_layer() {
        let stack = PaintStack::new([Color::rgb(0, 0, 0)]);
        let (out, _) = render_test(|ctx| {
            stack.render(
                ctx,
                &Data("path_data"),
                |layer, _| Ok(layer),
                |group| Ok(group),
            )
        });

        assert_xml(out, r#"<path d="path_data" fill="rgb(0,0,0)" />"#);
    }

    #[test]
    fn visits_single_layer() {
        let stack = PaintStack::new([Color::rgb(0, 0, 0)]);
        let (out, _) = render_test(|ctx| {
            stack.render(
                ctx,
                &Data("path_data"),
                |layer, _| layer.attr("visited", "true"),
                |group| group.attr("visited", "true"),
            )
        });

        assert_xml(
            out,
            r#"<path d="path_data" fill="rgb(0,0,0)" visited="true" />"#,
        );
    }

    #[test]
    fn renders_multiple_layers() {
        let stack = PaintStack::new([
            PaintLayer::from(Color::rgb(0, 0, 0)),
            PaintLayer::from(Color::rgb(1, 2, 3)).blend_mode(BlendMode::Multiply),
        ]);

        let (out, resources) = render_test(|ctx| {
            stack.render(
                ctx,
                &Data("path_data"),
                |layer, _| Ok(layer),
                |group| Ok(group),
            )
        });

        let path_iri = match resources.inner().first().unwrap() {
            Resource::Path(path) => path.iri(),
            _ => panic!("path not found"),
        };

        assert_xml(
            out,
            format!(
                r##"
<g style="isolation:isolate">
    <use href="#{path_iri}" fill="rgb(0,0,0)" />
    <use href="#{path_iri}" fill="rgb(1,2,3)" style="mix-blend-mode:multiply" />
</g>
"##,
            ),
        );
    }

    #[test]
    fn visits_group() {
        let stack = PaintStack::new([
            PaintLayer::from(Color::rgb(0, 0, 0)),
            PaintLayer::from(Color::rgb(1, 2, 3)).blend_mode(BlendMode::Multiply),
        ]);
        let (out, resources) = render_test(|ctx| {
            stack.render(
                ctx,
                &Data("path_data"),
                |layer, _| Ok(layer),
                |group| group.attr("visited", "true"),
            )
        });

        let path_iri = match resources.inner().first().unwrap() {
            Resource::Path(path) => path.iri(),
            _ => panic!("path not found"),
        };

        assert_xml(
            out,
            format!(
                r##"
<g style="isolation:isolate" visited="true">
    <use href="#{path_iri}" fill="rgb(0,0,0)" />
    <use href="#{path_iri}" fill="rgb(1,2,3)" style="mix-blend-mode:multiply" />
</g>
"##,
            ),
        );
    }

    #[test]
    fn visits_multiple_layers() {
        let stack = PaintStack::new([
            PaintLayer::from(Color::rgb(0, 0, 0)),
            PaintLayer::from(Color::rgb(1, 2, 3)).blend_mode(BlendMode::Multiply),
        ]);
        let (out, resources) = render_test(|ctx| {
            stack.render(
                ctx,
                &Data("path_data"),
                |layer, _| layer.attr("visited", "true"),
                |group| Ok(group),
            )
        });

        let path_iri = match resources.inner().first().unwrap() {
            Resource::Path(path) => path.iri(),
            _ => panic!("path not found"),
        };

        assert_xml(
            out,
            format!(
                r##"
<g style="isolation:isolate">
    <use href="#{path_iri}" fill="rgb(0,0,0)" visited="true" />
    <use href="#{path_iri}" fill="rgb(1,2,3)" style="mix-blend-mode:multiply" visited="true" />
</g>
"##,
            ),
        );
    }
}
