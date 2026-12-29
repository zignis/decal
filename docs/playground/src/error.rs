use crate::{
    api::type_label,
    translate::Script,
};
use rhai::{
    EvalAltResult,
    ParseErrorType,
};
use std::ops::Range;
use wasm_bindgen::prelude::wasm_bindgen;

/// An error in the source of a scene.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug)]
pub struct ScriptError {
    pub message: String,
    /// Start of the error (in UTF-16 code units).
    pub from: Option<usize>,
    /// End of the error (in UTF-16 code units).
    pub to: Option<usize>,
}

impl ScriptError {
    pub(crate) fn new(message: String, source: &str, range: Option<Range<usize>>) -> Self {
        let offset = |idx| source[..idx].encode_utf16().count();

        Self {
            message,
            from: range.as_ref().map(|range| offset(range.start)),
            to: range.as_ref().map(|range| offset(range.end)),
        }
    }

    /// Reads the error of a scene in JSON.
    pub(crate) fn from_json(error: &serde_json::Error, source: &str) -> Self {
        let position = format!(" at line {} column {}", error.line(), error.column());
        let message = error.to_string();
        let message = message.strip_suffix(&position).unwrap_or(&message);
        let line = source
            .split_inclusive('\n')
            .take(error.line().saturating_sub(1));
        let end = line.map(str::len).sum::<usize>() + error.column();
        let range = json_range(source, end, message);

        Self::new(message.to_string(), source, Some(range))
    }

    /// Reads the error of a script.
    pub(crate) fn from_script(
        mut error: Box<EvalAltResult>,
        script: &Script,
        source: &str,
    ) -> Self {
        // calls that led to the error
        while let EvalAltResult::ErrorInFunctionCall(_, _, inner, _) = *error {
            error = inner;
        }

        let position = error.take_position();
        let range = match (position.line(), position.position()) {
            (Some(line), Some(column)) => script.source_range(line, column),
            _ => None,
        };
        let code = range.as_ref().map_or("", |range| &source[range.clone()]);

        Self::new(message(&error, code), source, range)
    }
}

/// Returns the range of the JSON that caused an error at `end`.
fn json_range(source: &str, end: usize, message: &str) -> Range<usize> {
    let source = &source[..source.ceil_char_boundary(end)];

    // errors at the end of an object belong to its key
    if source.ends_with('}')
        && let Some((path, _)) = message.split_once(": ")
        && let Some(key) = path.rsplit('.').next()
    {
        let key = format!(r#""{key}""#);

        if let Some(start) = source.rfind(&key) {
            return start..start + key.len();
        }
    }

    let start = if let Some(string) = source.strip_suffix('"') {
        string.rfind('"')
    } else if source.ends_with(char::is_alphanumeric) {
        source
            .rfind(|c: char| !c.is_alphanumeric() && !matches!(c, '+' | '-' | '.'))
            .map(|idx| idx + 1)
    } else {
        source.char_indices().next_back().map(|(idx, _)| idx)
    };

    start.unwrap_or(0)..source.len()
}

/// Describes an error caused by `code`.
fn message(error: &EvalAltResult, code: &str) -> String {
    match error {
        EvalAltResult::ErrorVariableNotFound(..)
        | EvalAltResult::ErrorParsing(ParseErrorType::VariableUndefined(_), _) => {
            format!("cannot find `{code}`")
        }

        EvalAltResult::ErrorParsing(ParseErrorType::FnDuplicatedDefinition(..), _) => {
            format!("`{code}` is defined twice")
        }

        EvalAltResult::ErrorParsing(error, _) => error.to_string(),

        EvalAltResult::ErrorFunctionNotFound(signature, _) => missing_function(signature, code),

        EvalAltResult::ErrorPropertyNotFound(name, _) => format!("cannot find field `{name}`"),

        EvalAltResult::ErrorIndexingType(access, _) => {
            let ty = access.split(" [").next().unwrap_or(access);
            format!("{} has no fields or items", type_label(ty))
        }

        EvalAltResult::ErrorMismatchDataType(expected, found, _) => {
            format!(
                "expected {}, found {}",
                type_label(expected),
                type_label(found)
            )
        }

        EvalAltResult::ErrorFor(_) => "only lists and ranges can be used in a loop".to_string(),

        EvalAltResult::ErrorTooManyOperations(_) => "the scene takes too long to run".to_string(),

        EvalAltResult::ErrorStackOverflow(_) => "functions are nested too deeply".to_string(),

        EvalAltResult::ErrorRuntime(message, _) => message.to_string(),

        error => error.to_string(),
    }
}

/// Describes a call to a function that does not exist.
fn missing_function(signature: &str, code: &str) -> String {
    let (name, args) = signature.split_once(" (").unwrap_or((signature, ""));
    let args = args
        .trim_end_matches(')')
        .split(", ")
        .filter(|arg| !arg.is_empty());
    let args = args.map(type_label).collect::<Vec<_>>();
    let count = |args: &[String]| match args.len() {
        1 => "1 argument".to_string(),
        len => format!("{len} arguments"),
    };

    if name.starts_with(|c: char| c.is_ascii_punctuation() && c != '_') {
        return format!("cannot use `{name}` with {}", args.join(" and "));
    }

    match &args[..] {
        // only the names of functions have a suffix
        [this, args @ ..] if !name.ends_with('_') => {
            format!("{this} has no method `{code}` with {}", count(args))
        }
        [] => format!("cannot find `{code}`"),
        args => format!("cannot find `{code}` with {}", count(args)),
    }
}
