use decal::{
    grid::length,
    prelude::*,
};
use std::fs;

const YEAR: i32 = 2026;
const MONTH: u32 = 12;
const TODAY: u32 = 19;
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAYS: [&str; 7] = ["MON", "TUE", "WED", "THU", "FRI", "SAT", "SUN"];
const CELL: f32 = 48.0;
const TEXT: u32 = 0x4f545a;
const MUTED: u32 = 0xc4c8cb;
const LINE: u32 = 0xd6d6d6;

/// Days in a month of [`YEAR`] where month 0 is the december before
fn days_in_month(month: u32) -> u32 {
    let leap = YEAR % 4 == 0 && (YEAR % 100 != 0 || YEAR % 400 == 0);
    match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Weekday of the first day of [`MONTH`] from 0 for moday to 6 for sunday
fn first_weekday() -> u32 {
    const OFFSETS: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if MONTH < 3 { YEAR - 1 } else { YEAR };
    let sunday_first = (y + y / 4 - y / 100 + y / 400 + OFFSETS[MONTH as usize - 1] + 1) % 7;
    (sunday_first as u32 + 6) % 7
}

fn gradient(top: u32, bottom: u32) -> LinearGradient {
    LinearGradient::bottom().stops([(0.0, rgb(top)), (1.0, rgb(bottom))])
}

/// The cell at `index` in the month grid.
///
/// # Note
/// Days outside the month spill over into the months around it and are muted.
fn day(index: u32) -> Scene {
    let date = index as i32 - first_weekday() as i32 + 1;
    let length = days_in_month(MONTH) as i32;
    let (number, in_month) = if date < 1 {
        (date + days_in_month(MONTH - 1) as i32, false)
    } else if date > length {
        (date - length, false)
    } else {
        (date, true)
    };

    let (background, color, weight) = if in_month && number as u32 == TODAY {
        (gradient(0x7c8085, 0xa2a5a9), 0xffffff, FontWeight::Bold)
    } else if in_month {
        (gradient(0xffffff, 0xf0f0f0), TEXT, FontWeight::Normal)
    } else {
        (gradient(0xffffff, 0xf0f0f0), MUTED, FontWeight::Bold)
    };

    decal! {
        Text(number.to_string())
            .line_height(CELL)
            .text_align(TextAlign::Center)
            .background(background)
            .color(rgb(color))
            .font_weight(weight)
    }
}

fn main() {
    let fonts = FontRegistry::new().load_font(
        "IBM Plex Sans",
        include_bytes!("../fonts/IBMPlexSans-Var.ttf"),
    );
    let mut engine = Engine::new(EngineOptions::default().fonts(fonts));

    let columns = vec![length(CELL); 7];
    let cells = (first_weekday() + days_in_month(MONTH)).div_ceil(7) * 7;

    // gaps show the background through as grid lines
    let scene = decal! {
        Column {
            Row {
                Text(format!("{} {YEAR}", MONTHS[MONTH as usize - 1]))
                    // engraved look
                    .fx(Filter::drop_shadow(0.0, 1.0, 0.0, rgb(0xffffff)))
            }
                .height(CELL)
                .align_items(AlignItems::Center)
                .justify_content(JustifyContent::Center)
                .background(gradient(0xf6f6f6, 0xd9d9d9))
                .font_size(20.0)
                .font_weight(FontWeight::Bold)

            Grid {
                for (index, name) in WEEKDAYS.into_iter().enumerate() {
                    Text(name)
                        .text_align(TextAlign::Center)
                        .color(rgb(if index % 2 == 1 { MUTED } else { TEXT }))
                }
            }
                .grid_template_columns(columns.clone())
                .gap(1)
                .padding_y(6)
                .background(rgb(0xebebeb))
                .font_size(12.0)
                .font_weight(FontWeight::SemiBold)

            Grid {
                for index in 0..cells {
                    Scene(day(index))
                }
            }
                .grid_template_columns(columns)
                .gap(1)
        }
            .gap(1)
            .corner_radius(6)
            .overflow_hidden()
            .border_width(1)
            .border(rgb(0xc4c4c4))
            .background(rgb(LINE))
            .font_family("IBM Plex Sans")
            .font_size(16.0)
            .line_height(20.0)
            .color(rgb(TEXT))
    };

    let (svg, _size) = engine
        .vectorize(&scene, &VectorizeOptions::default())
        .unwrap();

    fs::write("./output.svg", svg).unwrap();

    let (pixmap, _size) = engine
        .rasterize(&scene, &RasterizeOptions::default().scale(2.0))
        .unwrap();

    pixmap.save_png("./output.png").unwrap();
}
