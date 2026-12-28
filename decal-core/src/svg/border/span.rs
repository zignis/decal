/// Borders thinner than this get longer dashes that don't look like dots.
const THIN_WIDTH: f32 = 3.0;

/// The part of a track drawn with the dashes or dots of one side.
#[derive(Debug, Clone, Copy)]
pub(super) struct Span {
    pub(super) start: f32,
    pub(super) end: f32,
    /// The width of the side.
    pub(super) width: f32,
    /// The width of the side before or zero if the span starts at a free end.
    pub(super) before: f32,
    /// The width of the side after or zero if the span ends at a free end.
    pub(super) after: f32,
}

/// A dash between two positions on a track.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Dash {
    pub(super) start: f32,
    pub(super) end: f32,
}

/// A dot centered on a position of a track.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Dot {
    pub(super) center: f32,
    pub(super) diameter: f32,
}

impl Span {
    /// Places dashes with even gaps along the span.
    pub(super) fn place_dashes(&self, dashes: &mut Vec<Dash>) {
        let (dash, gap) = dash_pattern(self.width);
        let head = if self.before > 0.0 { dash / 2.0 } else { dash };
        let tail = if self.after > 0.0 { dash / 2.0 } else { dash };
        // pairs of a gap and a dash follow the head
        let room = self.end - self.start - head - tail + dash;
        let preferred = (room / (dash + gap)).round();
        // keeps at least half of each gap
        let most = (room / (dash + gap / 2.0)).floor();
        let count = preferred.min(most);

        if count < 1.0 {
            dashes.push(Dash {
                start: self.start,
                end: self.end,
            });
            return;
        }

        let gap = room / count - dash;
        dashes.push(Dash {
            start: self.start,
            end: self.start + head,
        });

        for idx in 1..count as usize {
            let start = self.start + head + gap + (idx - 1) as f32 * (dash + gap);
            dashes.push(Dash {
                start,
                end: start + dash,
            });
        }

        dashes.push(Dash {
            start: self.end - tail,
            end: self.end,
        });
    }

    /// Places evenly spaced dots along the span.
    ///
    /// Returns `false` if the span is too short for its dots.
    pub(super) fn place_dots(&self, dots: &mut Vec<Dot>) -> bool {
        let radius = self.width / 2.0;
        let starts_at_corner = self.before > 0.0;
        let ends_at_corner = self.after > 0.0;

        let first = if starts_at_corner {
            self.start
        } else {
            self.start + radius
        };

        let last = if ends_at_corner {
            self.end
        } else {
            self.end - radius
        };

        let count = ((last - first) / (2.0 * self.width)).round().max(1.0);
        let step = (last - first) / count;

        for idx in 0..count as usize {
            // dot on a corner is as wide as the thinner side
            let diameter = if idx == 0 && starts_at_corner {
                self.width.min(self.before)
            } else {
                self.width
            };

            dots.push(Dot {
                center: first + idx as f32 * step,
                diameter,
            });
        }

        if !ends_at_corner {
            dots.push(Dot {
                center: last,
                diameter: self.width,
            });
        }

        last >= first
    }
}

/// Returns the length of a dash and of the gap after it.
fn dash_pattern(width: f32) -> (f32, f32) {
    if width < THIN_WIDTH {
        (3.0 * width, 2.0 * width)
    } else {
        (2.0 * width, width)
    }
}

/// Joins dashes that touch including the last and the first one on a track of
/// the given length.
pub(super) fn join(dashes: Vec<Dash>, length: f32) -> Vec<Dash> {
    let mut joined: Vec<Dash> = Vec::with_capacity(dashes.len());

    for dash in dashes {
        match joined.last_mut() {
            Some(last) if dash.start <= last.end => last.end = last.end.max(dash.end),
            _ => joined.push(dash),
        }
    }

    if let [first, .., last] = joined.as_mut_slice()
        && first.start + length <= last.end
    {
        last.end = last.end.max(first.end + length);
        joined.remove(0);
    }

    joined
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(start: f32, end: f32, width: f32, before: f32, after: f32) -> Span {
        Span {
            start,
            end,
            width,
            before,
            after,
        }
    }

    fn dash(start: f32, end: f32) -> Dash {
        Dash { start, end }
    }

    fn dot(center: f32, diameter: f32) -> Dot {
        Dot { center, diameter }
    }

    #[test]
    fn lengthens_dashes_of_thin_borders() {
        assert_eq!(dash_pattern(2.0), (6.0, 4.0));
        assert_eq!(dash_pattern(4.0), (8.0, 4.0));
    }

    #[test]
    fn centers_half_dashes_on_shared_corners() {
        let mut dashes = Vec::new();
        span(0.0, 96.0, 4.0, 4.0, 4.0).place_dashes(&mut dashes);
        assert_eq!(dashes.len(), 9);
        assert_eq!(dashes[0], dash(0.0, 4.0));
        assert_eq!(dashes[1], dash(8.0, 16.0));
        assert_eq!(dashes[7], dash(80.0, 88.0));
        assert_eq!(dashes[8], dash(92.0, 96.0));
    }

    #[test]
    fn ends_with_whole_dashes_at_free_ends() {
        let mut dashes = Vec::new();
        span(0.0, 100.0, 4.0, 0.0, 0.0).place_dashes(&mut dashes);
        // gaps stretch from 4 to 3.5 to fit
        assert_eq!(dashes.len(), 9);
        assert_eq!(dashes[0], dash(0.0, 8.0));
        assert_eq!(dashes[1], dash(11.5, 19.5));
        assert_eq!(dashes[7], dash(80.5, 88.5));
        assert_eq!(dashes[8], dash(92.0, 100.0));
    }

    #[test]
    fn draws_short_span_as_one_dash() {
        let mut dashes = Vec::new();
        span(10.0, 18.0, 4.0, 4.0, 4.0).place_dashes(&mut dashes);
        assert_eq!(dashes, [dash(10.0, 18.0)]);
    }

    #[test]
    fn joins_touching_dashes() {
        let dashes = vec![
            dash(0.0, 4.0),
            dash(4.0, 8.0),
            dash(12.0, 16.0),
            dash(36.0, 40.0),
        ];
        // last dash runs into the first one
        assert_eq!(join(dashes, 36.0), [dash(12.0, 16.0), dash(36.0, 44.0)]);
    }

    #[test]
    fn centers_dots_on_shared_corners() {
        let mut dots = Vec::new();
        assert!(span(0.0, 96.0, 4.0, 4.0, 4.0).place_dots(&mut dots));
        // dot on the last corner belongs to the next span
        assert_eq!(dots.len(), 12);
        assert_eq!(dots[0], dot(0.0, 4.0));
        assert_eq!(dots[11], dot(88.0, 4.0));
    }

    #[test]
    fn keeps_dots_inside_free_ends() {
        let mut dots = Vec::new();
        assert!(span(0.0, 100.0, 4.0, 0.0, 0.0).place_dots(&mut dots));
        assert_eq!(dots.len(), 13);
        assert_eq!(dots[0], dot(2.0, 4.0));
        assert_eq!(dots[12], dot(98.0, 4.0));
    }

    #[test]
    fn shrinks_corner_dot_to_thinner_side() {
        let mut dots = Vec::new();
        span(0.0, 48.0, 6.0, 2.0, 6.0).place_dots(&mut dots);
        assert_eq!(dots[0], dot(0.0, 2.0));
        assert_eq!(dots[1].diameter, 6.0);
    }

    #[test]
    fn reports_span_too_short_for_dots() {
        let mut dots = Vec::new();
        assert!(!span(0.0, 2.0, 4.0, 0.0, 0.0).place_dots(&mut dots));
    }
}
