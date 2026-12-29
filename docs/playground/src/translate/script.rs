use std::ops::Range;

/// A rhai script and the source its tokens were translated from.
#[derive(Default)]
pub struct Script {
    pub code: String,
    /// Position in `code` and the source range that was written there.
    pub(super) marks: Vec<(usize, Range<usize>)>,
}

impl Script {
    /// Returns the source range behind a position in the script.
    pub fn source_range(&self, line: usize, column: usize) -> Option<Range<usize>> {
        let mut lines = self.code.split_inclusive('\n');
        let line_start: usize = lines.by_ref().take(line - 1).map(str::len).sum();
        let line = lines.next()?;
        let column = line.char_indices().nth(column - 1)?.0;
        let next = self
            .marks
            .partition_point(|(position, _)| *position <= line_start + column);
        let (_, range) = self.marks.get(next.checked_sub(1)?)?;

        Some(range.clone())
    }
}

/// Returns the name a path has in the script.
///
/// # Note
/// The suffix keeps names apart from the reserved words of rhai.
pub fn script_name(path: &str) -> String {
    format!("{}_", path.replace("::", "__"))
}
