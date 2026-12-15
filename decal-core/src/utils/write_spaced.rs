use crate::utils::FloatWriter;
use std::fmt::Write;

/// Writes elements from an iterator separated by single spaces.
pub(crate) fn write_spaced<W, I, F, T>(
    out: &mut W,
    mut itr: I,
    mut write_element: F,
) -> std::fmt::Result
where
    W: Write,
    I: Iterator<Item = T>,
    F: FnMut(&mut W, T) -> std::fmt::Result,
{
    if let Some(first) = itr.next() {
        write_element(out, first)?;

        for value in itr {
            out.write_char(' ')?;
            write_element(out, value)?;
        }
    }

    Ok(())
}

/// Writes floats separated by single spaces.
pub(crate) fn write_floats<W, I>(out: &mut W, values: I) -> std::fmt::Result
where
    W: Write,
    I: IntoIterator<Item = f32>,
{
    write_spaced(out, values.into_iter(), FloatWriter::write_float)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::str_sink;
    use std::iter;

    #[test]
    fn writes_nothing_for_empty_iterator() {
        assert_eq!(
            str_sink(
                |out| write_spaced(out, iter::empty::<f32>(), |out, value| out
                    .write_float(value))
            ),
            ""
        );
    }

    #[test]
    fn writes_single_element_without_spaces() {
        assert_eq!(
            str_sink(|out| write_spaced(out, iter::once(15), |out, value| write!(out, "{value}"))),
            "15"
        );
    }

    #[test]
    fn writes_multiple_elements_with_spaces() {
        assert_eq!(
            str_sink(
                |out| write_spaced(out, [1, 2, 3, 4, 5].into_iter(), |out, value| write!(
                    out,
                    "{value}"
                ))
            ),
            "1 2 3 4 5"
        );
    }
}
