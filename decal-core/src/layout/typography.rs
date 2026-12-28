use crate::{
    macros::node_properties,
    primitives::{
        Ellipsize,
        FontFeatures,
        FontStyle,
        FontWeight,
        Paint,
        TextAlign,
        TextWrap,
    },
};

/// Stores both explicitly specified text properties and values inherited from
/// ancestor nodes during layout and rendering.
///
/// Most fields are optional and participate in cascading.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Typography {
    pub(crate) family: Option<String>,
    pub(crate) size: Option<f32>,
    pub(crate) line_height: Option<f32>,
    pub(crate) weight: Option<FontWeight>,
    pub(crate) color: Option<Paint>,
    pub(crate) style: Option<FontStyle>,
    pub(crate) letter_spacing: Option<f32>,
    pub(crate) features: Option<FontFeatures>,
    pub(crate) tab_size: Option<u16>,
    pub(crate) align: Option<TextAlign>,
    pub(crate) wrap: Option<TextWrap>,
    pub(crate) ellipsize: Option<Ellipsize>,
}

node_properties!(Typography {
    TextStyle {
        /// The color of the text.
        "color" => [color],
        /// The font family of the text.
        "font_family" => [family],
        /// The font size of the text.
        "font_size" => [size] as Number,
        /// The line height of the text.
        "line_height" => [line_height] as Number,
        /// The font weight of the text.
        "font_weight" => [weight],
        /// The font style of the text.
        "font_style" => [style],
        /// The space between the letters.
        "letter_spacing" => [letter_spacing] as Number,
        /// The OpenType features of the font.
        "font_features" => [features],
        /// The distance between tab stops as a number of spaces.
        "tab_size" => [tab_size],
        /// The horizontal alignment of the text.
        "text_align" => [align],
        /// Where lines of text can wrap.
        "text_wrap" => [wrap],
        /// Where text that does not fit is cut off and the number of lines
        /// that are kept.
        "ellipsize" => [ellipsize],
    }
});

impl Typography {
    /// Cascades typography properties from a parent typography context.
    ///
    /// Any field that is not explicitly set on `self` will inherit the
    /// corresponding value from `parent`. Fields that are already set are left
    /// unchanged.
    pub(crate) fn cascade_from(&mut self, parent: &Typography) {
        macro_rules! inherit {
            ($field:ident) => {
                if self.$field.is_none() {
                    self.$field = parent.$field.clone();
                }
            };
        }

        inherit!(family);
        inherit!(size);
        inherit!(line_height);
        inherit!(weight);
        inherit!(color);
        inherit!(style);
        inherit!(letter_spacing);
        inherit!(features);
        inherit!(tab_size);
        inherit!(align);
        inherit!(wrap);
        inherit!(ellipsize);
    }
}
