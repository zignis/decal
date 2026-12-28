use crate::{
    layout::ImageSource,
    macros::{
        nf32,
        properties,
    },
    primitives::{
        CrossOrigin,
        Length,
        PatternContentUnits,
    },
    svg::ResourceIri,
    utils::ElementWriter,
};
#[cfg(feature = "serde")]
use json::ImagePosition;
use smart_default::SmartDefault;
use std::fmt::Display;
use strict_num::NormalizedF32;

/// The image-based paint config.
#[derive(Debug, Hash, Eq, PartialEq, Clone, SmartDefault)]
pub struct ImagePaint {
    source: ImageSource,
    #[default(nf32!(0.5))]
    x: NormalizedF32,
    #[default(nf32!(0.5))]
    y: NormalizedF32,
    #[default(NormalizedF32::ONE)]
    width: NormalizedF32,
    #[default(NormalizedF32::ONE)]
    height: NormalizedF32,
    cross_origin: Option<CrossOrigin>,
}

properties!(ImagePaint requires ["source"] {
    /// The URL of the image or its SVG markup.
    "source" => [source],
    /// The horizontal position. `0` is left and `1` is right.
    "x" => [x] as Number,
    /// The vertical position. `0` is top and `1` is bottom.
    "y" => [y] as Number,
    /// The width relative to the node.
    "width" => [width] as Number,
    /// The height relative to the node.
    "height" => [height] as Number,
    /// Whether credentials are sent when the image is fetched.
    "cross_origin" => [cross_origin],
    input {
        /// The name of the position.
        "position" => [x, y] with ImagePosition::anchor,
    }
});

impl ImagePaint {
    /// Creates a new [`ImagePaint`] instance.
    pub fn new<S>(source: S) -> Self
    where
        S: Into<ImageSource>,
    {
        Self {
            source: source.into(),
            ..Default::default()
        }
    }

    /// Sets the horizontal anchor position of the image.
    pub fn x(mut self, x: f32) -> Self {
        self.x = nf32!(x);
        self
    }

    /// Sets the vertical anchor position of the image.
    pub fn y(mut self, y: f32) -> Self {
        self.y = nf32!(y);
        self
    }

    /// Sets the normalized (relative to the painted node) width of the image.
    pub fn width(mut self, width: f32) -> Self {
        self.width = nf32!(width);
        self
    }

    /// Sets the normalized (relative to the painted node) height of the image.
    pub fn height(mut self, height: f32) -> Self {
        self.height = nf32!(height);
        self
    }

    /// Sets the cross-origin policy for the image.
    pub fn cross_origin<T>(mut self, value: T) -> Self
    where
        T: Into<Option<CrossOrigin>>,
    {
        self.cross_origin = value.into();
        self
    }

    /// Positions the image in the top-left corner of the painted node.
    pub fn top_left(self) -> Self {
        self.x(0.0).y(0.0)
    }

    /// Positions the image in the top-center of the painted node.
    pub fn top_center(self) -> Self {
        self.x(0.5).y(0.0)
    }

    /// Positions the image in the top-right corner of the painted node.
    pub fn top_right(self) -> Self {
        self.x(1.0).y(0.0)
    }

    /// Positions the image in the middle-left of the painted node.
    pub fn middle_left(self) -> Self {
        self.x(0.0).y(0.5)
    }

    /// Positions the image in the center of the painted node.
    pub fn center(self) -> Self {
        self.x(0.5).y(0.5)
    }

    /// Positions the image in the middle-right of the painted node.
    pub fn middle_right(self) -> Self {
        self.x(1.0).y(0.5)
    }

    /// Positions the image in the bottom-left corner of the painted node.
    pub fn bottom_left(self) -> Self {
        self.x(0.0).y(1.0)
    }

    /// Positions the image in the bottom-center of the painted node.
    pub fn bottom_center(self) -> Self {
        self.x(0.5).y(1.0)
    }

    /// Positions the image in the bottom-right corner of the painted node.
    pub fn bottom_right(self) -> Self {
        self.x(1.0).y(1.0)
    }

    /// Returns the href of the inner source if its an image.
    pub(crate) fn as_href(&self) -> Option<&str> {
        self.source.as_href()
    }
}

impl ResourceIri for ImagePaint {}

impl Display for ImagePaint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        ElementWriter::new(f, "pattern")?
            .attr("id", (self.iri(),))?
            .attr(
                "patternContentUnits",
                (PatternContentUnits::ObjectBoundingBox,),
            )?
            .attr("width", Length::<false, true>::units(1.0))?
            .attr("height", Length::<false, true>::units(1.0))?
            .content(|out| {
                ElementWriter::new(out, "image")?
                    .attr("href", (&self.source,))?
                    .attr("preserveAspectRatio", "none")?
                    .attrs([
                        ("x", (1.0 - self.width.get()) * self.x.get()),
                        ("y", (1.0 - self.height.get()) * self.y.get()),
                        ("width", self.width.get()),
                        ("height", self.height.get()),
                    ])?
                    .attr("crossorigin", self.cross_origin.map(|x| (x,)))?
                    .close()
            })?
            .close()
    }
}

#[cfg(feature = "serde")]
mod json {
    use super::ImagePaint;
    use serde::Deserialize;
    use strict_num::NormalizedF32;

    /// The position of an image in the painted node.
    #[derive(Deserialize)]
    #[serde(rename_all = "snake_case")]
    #[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
    pub(super) enum ImagePosition {
        TopLeft,
        TopCenter,
        TopRight,
        MiddleLeft,
        Center,
        MiddleRight,
        BottomLeft,
        BottomCenter,
        BottomRight,
    }

    impl ImagePosition {
        /// Returns the horizontal and vertical position.
        pub(super) fn anchor(self) -> [NormalizedF32; 2] {
            let image = ImagePaint::default();
            let image = match self {
                Self::TopLeft => image.top_left(),
                Self::TopCenter => image.top_center(),
                Self::TopRight => image.top_right(),
                Self::MiddleLeft => image.middle_left(),
                Self::Center => image.center(),
                Self::MiddleRight => image.middle_right(),
                Self::BottomLeft => image.bottom_left(),
                Self::BottomCenter => image.bottom_center(),
                Self::BottomRight => image.bottom_right(),
            };

            [image.x, image.y]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        primitives::Paint,
        test_utils::assert_xml,
    };

    #[test]
    fn renders_image_paint() {
        let img = ImagePaint::new("test");

        assert_eq!(
            Paint::image(img.clone()).to_string(),
            format!(r"url(#{})", img.iri())
        );

        assert_xml(
            img.to_string(),
            format!(
                r#"
<pattern id="{}" patternContentUnits="objectBoundingBox" width="1" height="1">
    <image href="test" preserveAspectRatio="none" x="0" y="0" width="1" height="1" />
</pattern>
"#,
                img.iri()
            ),
        );
    }
}
