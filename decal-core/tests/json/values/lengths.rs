use crate::{
    case::Case,
    nodes::node,
};
use decal::prelude::*;

pub fn cases() -> Vec<Case> {
    cases!(node {
        Length::auto: Block::new().margin(Length::<true, true>::auto()),
            { "type": "block", "margin": "auto" };
        Length::percent: Block::new().width(Length::percent(12.5)),
            { "type": "block", "width": "12.5%" };
        Length::percent_normalized: Block::new().width(Length::percent_normalized(0.125)),
            { "type": "block", "width": "12.5%" };
        Length::zero: Block::new().width(Length::zero()), { "type": "block", "width": 0 };
        Length::units: Block::new().margin(Length::<true, true>::units(-1.5)),
            { "type": "block", "margin": -1.5 };
        auto: Block::new().margin_left(auto()),
            { "type": "block", "margin_left": "auto" }
            => { "type": "block", "margin": [0, 0, 0, "auto"] };
        pct: Block::new().width(pct(33.3)), { "type": "block", "width": "33.3%" };
        units: Block::new().width(units(10)), { "type": "block", "width": 10 };
        zero: Block::new().width(zero()), { "type": "block", "width": 0 };
        LengthExtension::units: Block::new().width(120.0.units()),
            { "type": "block", "width": 120 };
        LengthExtension::pct: Block::new().width(50.0.pct()),
            { "type": "block", "width": "50%" };

        Corner::from_values:
            Block::new().corner_radius(Corner::from_values(1.into(), 2.into(), 3.into(), 4.into())),
            { "type": "block", "corner_radius": [1, 2, 3, 4] };
        Rect::from_values:
            Block::new().margin(Rect::from_values(1.into(), 2.into(), 3.into(), 4.into())),
            { "type": "block", "margin": [1, 2, 3, 4] };
        Size::from_values: Block::new().size(Size::from_values(1.into(), 2.into())),
            { "type": "block", "size": [1, 2] } => { "type": "block", "width": 1, "height": 2 };
        Point::from_values:
            Block::new().overflow(Point::from_values(Overflow::Visible, Overflow::Hidden)),
            { "type": "block", "overflow": ["visible", "hidden"] };
    })
}
