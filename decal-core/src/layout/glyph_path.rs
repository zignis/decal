use crate::{
    layout::Bounds,
    utils::{
        FloatWriter,
        to_units,
    },
};
use cosmic_text::Command;
use std::fmt::Write;
use zeno::Point;

/// The outline of a glyph relative to its first point.
///
/// # Note
///
/// Outlines are built once per glyph and size, and are written at any given
/// position by prefixing them with an absolute move-to of their first point.
#[derive(Debug)]
pub(crate) struct GlyphPath {
    /// The first point of the outline (relative to the glyph origin).
    start: (i64, i64),
    /// The path SVG data.
    data: Box<str>,
    /// The area covered by the outline (relative to the glyph origin).
    ink: Bounds,
    /// Whether the outline is drawn clockwise.
    clockwise: bool,
}

impl GlyphPath {
    /// Builds the path of a glyph outline.
    ///
    /// The commands have the y axis pointing up.
    ///
    /// Returns `None` if the outline draws nothing.
    pub(crate) fn new(commands: &[Command]) -> Option<Self> {
        let is_empty = commands
            .iter()
            .all(|command| matches!(command, Command::MoveTo(_) | Command::Close));

        if is_empty {
            return None;
        }

        let (start, rest) = match commands.split_first() {
            Some((Command::MoveTo(point), rest)) => (units(*point), rest),
            _ => ((0, 0), commands),
        };

        let mut data = RelativePath {
            out: String::with_capacity(rest.len() * 16),
            current: start,
            subpath_start: start,
        };

        for command in rest {
            data.command(command);
        }

        Some(Self {
            start,
            data: data.out.into_boxed_str(),
            ink: ink_bounds(commands),
            clockwise: is_clockwise(commands),
        })
    }

    /// Returns whether the outline is drawn clockwise.
    pub(crate) fn is_clockwise(&self) -> bool {
        self.clockwise
    }

    /// Returns the area covered by the outline with its origin at `(x, y)`.
    pub(crate) fn ink(&self, x: f32, y: f32) -> Bounds {
        self.ink.transform(usvg::Transform::from_translate(x, y))
    }

    /// Writes the outline with its origin at `(x, y)`.
    pub(crate) fn write<W>(&self, out: &mut W, x: i64, y: i64) -> std::fmt::Result
    where
        W: Write,
    {
        out.write_char('M')?;
        out.write_units(x + self.start.0)?;
        out.write_char(' ')?;
        out.write_units(y + self.start.1)?;
        out.write_str(&self.data)
    }
}

/// Converts an outline point to units with flipped y axis.
fn units(point: Point) -> (i64, i64) {
    (to_units(point.x), to_units(-point.y))
}

/// Returns the area covered by outline commands (y axis pointing down).
fn ink_bounds(commands: &[Command]) -> Bounds {
    let mut bounds = Bounds::Empty;
    let mut add = |point: Point| {
        bounds = bounds.union(Bounds::from_ltrb(point.x, -point.y, point.x, -point.y));
    };

    for command in commands {
        match *command {
            Command::MoveTo(point) | Command::LineTo(point) => add(point),
            Command::QuadTo(control, point) => {
                add(control);
                add(point);
            }
            Command::CurveTo(c1, c2, point) => {
                add(c1);
                add(c2);
                add(point);
            }
            Command::Close => {}
        }
    }

    bounds
}

/// Returns whether outline commands draw clockwise (y axis pointing up).
fn is_clockwise(commands: &[Command]) -> bool {
    let mut area = 0.0;
    let mut contour = Vec::new();

    for command in commands {
        match *command {
            Command::MoveTo(point) | Command::LineTo(point) => contour.push(point),
            Command::QuadTo(control, point) => contour.extend([control, point]),
            Command::CurveTo(c1, c2, point) => contour.extend([c1, c2, point]),
            Command::Close => {
                area += signed_area(&contour);
                contour.clear();
            }
        }
    }

    area < 0.0
}

/// Returns twice the area of a polygon (negative if its points are clockwise).
fn signed_area(points: &[Point]) -> f32 {
    let mut area = 0.0;

    for (idx, point) in points.iter().enumerate() {
        let next = points[(idx + 1) % points.len()];
        area += point.x * next.y - next.x * point.y;
    }

    area
}

/// Writer of relative path commands.
struct RelativePath {
    /// The path SVG data.
    out: String,
    /// The current point.
    current: (i64, i64),
    /// The first point of the current subpath.
    subpath_start: (i64, i64),
}

impl RelativePath {
    /// Writes an outline command.
    fn command(&mut self, command: &Command) {
        match *command {
            Command::MoveTo(point) => {
                let point = units(point);
                self.out.push('m');
                self.point(point);
                self.current = point;
                self.subpath_start = point;
            }

            Command::LineTo(point) => {
                let point = units(point);
                let (dx, dy) = (point.0 - self.current.0, point.1 - self.current.1);

                if dy == 0 {
                    self.out.push('h');
                    self.number(dx, true);
                } else if dx == 0 {
                    self.out.push('v');
                    self.number(dy, true);
                } else {
                    self.out.push('l');
                    self.point(point);
                }

                self.current = point;
            }

            Command::QuadTo(control, point) => {
                let point = units(point);
                self.out.push('q');
                self.point(units(control));
                self.point(point);
                self.current = point;
            }

            Command::CurveTo(c1, c2, point) => {
                let point = units(point);
                self.out.push('c');
                self.point(units(c1));
                self.point(units(c2));
                self.point(point);
                self.current = point;
            }

            Command::Close => {
                self.out.push('z');
                self.current = self.subpath_start;
            }
        }
    }

    /// Writes a point relative to the current point.
    fn point(&mut self, point: (i64, i64)) {
        let first = self.out.ends_with(['m', 'l', 'q', 'c']);
        self.number(point.0 - self.current.0, first);
        self.number(point.1 - self.current.1, false);
    }

    /// Writes a number of units separated from the previous number by a space
    /// (unless negative).
    ///
    /// `first` is whether the number directly follows a command.
    #[expect(clippy::expect_used, reason = "writing to a string cannot fail")]
    fn number(&mut self, units: i64, first: bool) {
        if !first && units >= 0 {
            self.out.push(' ');
        }

        self.out
            .write_units(units)
            .expect("writing to string failed");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(x: f32, y: f32) -> Point {
        Point::new(x, y)
    }

    fn write(path: &GlyphPath, x: i64, y: i64) -> String {
        let mut out = String::new();
        path.write(&mut out, x, y).unwrap();
        out
    }

    #[test]
    fn skips_outlines_without_drawing_commands() {
        assert!(GlyphPath::new(&[]).is_none());
        assert!(GlyphPath::new(&[Command::MoveTo(point(1.0, 1.0)), Command::Close]).is_none());
    }

    #[test]
    fn writes_relative_commands_from_origin() {
        let path = GlyphPath::new(&[
            Command::MoveTo(point(1.0, 2.0)),
            Command::LineTo(point(3.0, 2.0)),
            Command::LineTo(point(3.0, 5.5)),
            Command::LineTo(point(1.0, 0.0)),
            Command::QuadTo(point(0.5, 0.25), point(1.0, 2.0)),
            Command::CurveTo(point(2.0, 3.0), point(-1.0, 4.0), point(1.0, 2.0)),
            Command::Close,
        ])
        .unwrap();

        // first point is 2 above the origin as y if flipped
        assert_eq!(
            write(&path, 100_000, 200_000),
            "M11 18h2v-3.5l-2 5.5q-0.5-0.25 0-2c1-1-2-2 0 0z"
        );
    }

    #[test]
    fn measures_ink_with_control_points() {
        let path = GlyphPath::new(&[
            Command::MoveTo(point(1.0, 2.0)),
            Command::QuadTo(point(4.0, 6.0), point(3.0, -1.0)),
            Command::Close,
        ])
        .unwrap();

        // y points down
        assert_eq!(
            path.ink(10.0, 20.0),
            Bounds::from_ltrb(11.0, 14.0, 14.0, 21.0)
        );
    }

    #[test]
    fn detects_the_direction_of_outlines() {
        let corners = [point(0.0, 0.0), point(0.0, 4.0), point(4.0, 4.0)];
        let outline = |[a, b, c]: [Point; 3]| {
            GlyphPath::new(&[
                Command::MoveTo(a),
                Command::LineTo(b),
                Command::QuadTo(c, c),
                Command::Close,
            ])
            .unwrap()
        };

        assert!(outline(corners).is_clockwise());

        let [a, b, c] = corners;
        assert!(!outline([c, b, a]).is_clockwise());
    }

    #[test]
    fn closing_returns_to_the_start_of_the_subpath() {
        let path = GlyphPath::new(&[
            Command::MoveTo(point(0.0, 0.0)),
            Command::LineTo(point(4.0, 4.0)),
            Command::Close,
            Command::MoveTo(point(1.0, 1.0)),
            Command::LineTo(point(2.0, 3.0)),
            Command::Close,
        ])
        .unwrap();

        assert_eq!(write(&path, 0, 0), "M0 0l4-4zm1-1l1-2z");
    }
}
