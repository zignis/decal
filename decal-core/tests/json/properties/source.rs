//! Reads usage of `properties!` macro from the source code.

use crate::coverage::api::{
    is_test,
    read_all,
    source,
};
use syn::{
    Attribute,
    Expr,
    Ident,
    Item,
    LitStr,
    Token,
    braced,
    bracketed,
    ext::IdentExt,
    parse::{
        Parse,
        ParseStream,
    },
    punctuated::Punctuated,
    token::{
        Brace,
        Bracket,
    },
};

/// A type with its properties.
pub struct Table {
    pub name: String,
    pub required: Vec<String>,
    pub keys: Vec<Key>,
}

pub struct Key {
    pub name: String,
    pub fields: Vec<String>,
    /// Whether the key is only read.
    pub is_input: bool,
    /// Whether a function converts the value.
    pub is_converted: bool,
}

/// The types in the call of a macro.
struct Tables(Vec<Table>);

impl Parse for Tables {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut tables = Vec::new();

        while !input.is_empty() {
            tables.push(input.parse()?);
        }

        Ok(Self(tables))
    }
}

impl Parse for Table {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name = input.parse::<Ident>()?.to_string();
        let mut required = Vec::new();

        if !input.peek(Brace) {
            let word: Ident = input.parse()?;
            assert_eq!(word, "requires");

            let content;
            bracketed!(content in input);

            for key in Punctuated::<LitStr, Token![,]>::parse_terminated(&content)? {
                required.push(key.value());
            }
        }

        let content;
        braced!(content in input);

        let mut keys = Vec::new();
        parse_keys(&content, false, &mut keys)?;

        Ok(Self {
            name,
            required,
            keys,
        })
    }
}

/// Reads keys and the groups of keys around them.
fn parse_keys(input: ParseStream, is_input: bool, keys: &mut Vec<Key>) -> syn::Result<()> {
    while !input.is_empty() {
        Attribute::parse_outer(input)?;

        if input.peek(LitStr) {
            keys.push(parse_key(input, is_input)?);
        } else {
            let group: Ident = input.parse()?;
            let content;

            braced!(content in input);
            parse_keys(&content, is_input || group == "input", keys)?;
        }
    }

    Ok(())
}

fn parse_key(input: ParseStream, is_input: bool) -> syn::Result<Key> {
    let name = input.parse::<LitStr>()?.value();
    input.parse::<Token![=>]>()?;
    assert!(input.peek(Bracket), "`{name}` has no list of fields");

    let content;
    bracketed!(content in input);
    let mut fields = Vec::new();

    for field in Punctuated::<Field, Token![,]>::parse_terminated(&content)? {
        fields.push(field.0);
    }

    if input.parse::<Option<Token![as]>>()?.is_some() {
        input.parse::<Ident>()?;
    }

    let is_converted = !input.peek(Token![,]);

    if is_converted {
        let word: Ident = input.parse()?;
        assert_eq!(word, "with");
        input.parse::<Expr>()?;
    }

    input.parse::<Token![,]>()?;

    Ok(Key {
        name,
        fields,
        is_input,
        is_converted,
    })
}

/// The path of a field.
struct Field(String);

impl Parse for Field {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let path =
            Punctuated::<Ident, Token![.]>::parse_separated_nonempty_with(input, Ident::parse_any)?;
        let names: Vec<_> = path.iter().map(ToString::to_string).collect();
        Ok(Self(names.join(".")))
    }
}

/// Returns all types that use the macro.
pub fn tables() -> Vec<Table> {
    let mut tables = Vec::new();

    for file in read_all(&source(), |_| false) {
        add_tables(&file.items, &mut tables);
    }

    tables
}

fn add_tables(items: &[Item], tables: &mut Vec<Table>) {
    for item in items {
        match item {
            Item::Macro(call)
                if call.mac.path.is_ident("properties")
                    || call.mac.path.is_ident("node_properties") =>
            {
                let Tables(new) = call.mac.parse_body().unwrap();
                tables.extend(new);
            }
            Item::Mod(module) if !is_test(&module.attrs) => {
                if let Some((_, items)) = &module.content {
                    add_tables(items, tables);
                }
            }
            _ => {}
        }
    }
}
