use crate::{
    case::Case,
    paints::paint,
};
use decal::prelude::*;

pub fn cases() -> Vec<Case> {
    cases!(paint {
        Color::rgb: Color::rgb(255, 128, 0), "#ff8000";
        Color::rgb: Color::rgb(255, 128, 0), "rgb(255 128 0)" => "#ff8000";
        Color::rgba: Color::rgba(255, 128, 0, 0.5), "rgba(255, 128, 0, 0.5)" => "#ff800080";
        Color::rgba: Color::rgba(0, 0, 0, 0.0), "transparent" => "#00000000";
        Color::parse: Color::parse("rebeccapurple"), "rebeccapurple" => "#663399";
        Color::try_parse: Color::try_parse("#f80").unwrap(), "#f80" => "#ff8800";
        Color::from: Color::from("red"), "red" => "#ff0000";
        Color::from: Color::from("red".to_string()), "red" => "#ff0000";
        Color::from: Color::from([255, 0, 0]), "#ff0000";
        Color::from: Color::from(([255, 0, 0], 0.5)), "#ff000080";
        rgb: rgb(0xff8000), "#ff8000";
        rgba: rgba(0xff800080), "#ff800080";
    })
}
