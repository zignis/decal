//! Translates the (pseudo) rust used to write scenes into a rhai script.

pub use script::{
    Script,
    script_name,
};

use crate::ScriptError;
use decal_syntax::SceneTree;
use proc_macro2::{
    LexError,
    Span,
    TokenStream,
};
use std::collections::HashSet;
use syn::{
    Block,
    Error,
    Ident,
    Result,
    Stmt,
    ext::IdentExt,
    parse::{
        ParseStream,
        Parser,
    },
    spanned::Spanned,
    token,
};

mod control_flow;
mod expr;
mod macros;
mod names;
mod operators;
mod pattern;
mod scene;
mod script;
mod stmts;

/// Translates the source of a scene.
pub fn translate(source: &str) -> std::result::Result<Script, ScriptError> {
    // drop the sources of the previous runs
    proc_macro2::extra::invalidate_current_thread_spans();

    let tokens = source
        .parse::<TokenStream>()
        .map_err(|error| token_error(&error, source))?;
    let mut translator = Translator::default();
    let result = parse
        .parse2(tokens)
        .and_then(|program| translator.program(&program));

    match result {
        Ok(()) => Ok(translator.script),
        Err(error) => {
            let range = match error.span().byte_range() {
                // source ended too early
                range if range.is_empty() => source.len()..source.len(),
                range => range,
            };
            Err(ScriptError::new(error.to_string(), source, Some(range)))
        }
    }
}

/// Describes code that cannot be split into tokens.
fn token_error(error: &LexError, source: &str) -> ScriptError {
    let start = error.span().byte_range().start;
    let token = source[start..].chars().next();
    let message = match token {
        Some('(' | '[' | '{') => "this bracket is not closed",
        Some(')' | ']' | '}') => "this bracket does not match an open bracket",
        Some('"') => "this string is not closed",
        _ => "this is not valid Rust",
    };
    let end = start + token.map_or(0, char::len_utf8);

    ScriptError::new(message.to_string(), source, Some(start..end))
}

enum Program {
    /// Contents of a `decal!` macro.
    Tree(SceneTree),
    /// Statements that end with a scene.
    Statements(Vec<Stmt>),
}

fn parse(input: ParseStream) -> Result<Program> {
    let starts_with_node = input
        .fork()
        .call(Ident::parse_any)
        .is_ok_and(|name| is_type(&name))
        && (input.peek2(token::Brace) || input.peek2(token::Paren));

    if starts_with_node {
        input.parse().map(Program::Tree)
    } else {
        input.call(Block::parse_within).map(Program::Statements)
    }
}

/// Returns `true` for names of types and constants.
fn is_type(name: &Ident) -> bool {
    name.to_string().starts_with(char::is_uppercase)
}

fn unsupported(syntax: impl Spanned) -> Error {
    Error::new(
        syntax.span(),
        "this syntax is not supported in the playground",
    )
}

#[derive(Default)]
struct Translator {
    script: Script,
    /// Variables that hold a closure.
    closures: HashSet<String>,
    /// Number of variables that are not part of the source.
    temps: usize,
}

impl Translator {
    fn push(&mut self, code: &str) {
        self.script.code.push_str(code);
    }

    /// Marks the code written next as translated from `span`.
    fn mark(&mut self, span: Span) {
        let position = self.script.code.len();
        self.script.marks.push((position, span.byte_range()));
    }

    /// Returns the name of a new variable.
    fn temp(&mut self) -> String {
        self.temps += 1;
        format!("t{}", self.temps)
    }
}
