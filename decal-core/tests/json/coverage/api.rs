//! Reads the public API from the source code.

use std::{
    collections::{
        BTreeMap,
        BTreeSet,
    },
    fs,
    path::{
        Path,
        PathBuf,
    },
};
use syn::{
    Attribute,
    File,
    GenericArgument,
    ImplItem,
    Item,
    ItemImpl,
    PathArguments,
    TraitItem,
    Type,
    Visibility,
};

pub fn source() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

fn read(path: impl AsRef<Path>) -> File {
    syn::parse_file(&fs::read_to_string(path).unwrap()).unwrap()
}

/// Returns `true` for the module with the JSON form of a type.
fn is_json(path: &Path) -> bool {
    path.file_stem().is_some_and(|name| name == "json")
}

/// Reads all files in a directory except for skipped paths.
pub fn read_all(directory: &Path, is_skipped: fn(&Path) -> bool) -> Vec<File> {
    let mut files = Vec::new();

    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();

        if is_skipped(&path) {
            continue;
        }

        if path.is_dir() {
            files.extend(read_all(&path, is_skipped));
        } else {
            files.push(read(path));
        }
    }

    files
}

/// Reads the files of the public modules.
fn public_files() -> Vec<File> {
    let mut files = Vec::new();

    for item in read(source().join("lib.rs")).items {
        if let Item::Mod(module) = item
            && is_public(&module.vis)
        {
            let directory = source().join(module.ident.to_string());

            if directory.is_dir() {
                files.extend(read_all(&directory, is_json));
            } else {
                files.push(read(directory.with_extension("rs")));
            }
        }
    }

    files
}

fn is_public(visibility: &Visibility) -> bool {
    matches!(visibility, Visibility::Public(_))
}

pub fn is_test(attributes: &[Attribute]) -> bool {
    attributes.iter().any(|attribute| {
        attribute.path().is_ident("cfg")
            && attribute
                .parse_args::<syn::Path>()
                .is_ok_and(|condition| condition.is_ident("test"))
    })
}

/// The types and items of the public API.
#[derive(Default)]
pub struct Api {
    types: BTreeSet<String>,
    /// The methods, functions, consts and enum values.
    pub items: BTreeSet<String>,
}

impl Api {
    pub fn read() -> Self {
        let mut api = Self::default();
        let files = public_files();

        for file in &files {
            api.add_types(&file.items);
        }

        for file in &files {
            api.add_items(&file.items);
        }

        api
    }

    fn add_types(&mut self, items: &[Item]) {
        for item in items {
            match item {
                Item::Struct(item) if is_public(&item.vis) => {
                    self.types.insert(item.ident.to_string());
                }
                Item::Enum(item) if is_public(&item.vis) => {
                    self.types.insert(item.ident.to_string());
                }
                _ => {}
            }
        }
    }

    fn add_items(&mut self, items: &[Item]) {
        for item in items {
            match item {
                Item::Fn(item) if is_public(&item.vis) => {
                    self.items.insert(item.sig.ident.to_string());
                }

                Item::Const(item) if is_public(&item.vis) => {
                    self.items.insert(item.ident.to_string());
                }

                Item::Enum(item) if is_public(&item.vis) => {
                    for variant in &item.variants {
                        self.add(&item.ident, &variant.ident);
                    }
                }

                Item::Trait(item) if is_public(&item.vis) => {
                    for method in &item.items {
                        match method {
                            TraitItem::Fn(method) => self.add(&item.ident, &method.sig.ident),
                            TraitItem::Const(constant) => self.add(&item.ident, &constant.ident),
                            // first arg is the name of the method
                            TraitItem::Macro(call) => {
                                let arg = call.mac.tokens.clone().into_iter().next();
                                self.add(&item.ident, arg.unwrap());
                            }
                            _ => {}
                        }
                    }
                }

                Item::Impl(item) => self.add_impl(item),

                Item::Mod(module) if !is_test(&module.attrs) && module.ident != "json" => {
                    if let Some((_, items)) = &module.content {
                        self.add_items(items);
                    }
                }

                _ => {}
            }
        }
    }

    fn add_impl(&mut self, item: &ItemImpl) {
        let Some((name, primitive)) = type_names(&item.self_ty) else {
            return;
        };

        if !self.types.contains(&name) {
            return;
        }

        if let Some((path, _)) = &item.trait_ {
            if path.segments.last().unwrap().ident == "From" {
                self.add(&name, "from");
            }

            return;
        }

        // filter primitives have the methods of their builder
        let owner = match primitive {
            Some(primitive) if self.types.contains(&primitive) => {
                format!("filter_primitives::{primitive}")
            }
            _ => name,
        };

        for method in &item.items {
            match method {
                ImplItem::Fn(method) if is_public(&method.vis) => {
                    self.add(&owner, &method.sig.ident);
                }
                ImplItem::Const(constant) if is_public(&constant.vis) => {
                    self.add(&owner, &constant.ident);
                }
                _ => {}
            }
        }
    }

    fn add(&mut self, owner: impl ToString, name: impl ToString) {
        let (owner, name) = (owner.to_string(), name.to_string());
        self.items.insert(format!("{owner}::{name}"));
    }
}

/// Returns the name of a type of this crate and that of its last arg.
fn type_names(ty: &Type) -> Option<(String, Option<String>)> {
    let Type::Path(path) = ty else {
        return None;
    };

    // types of other crates have the name of the crate
    let segment = path.path.segments.first()?;

    if path.path.segments.len() > 1 {
        return None;
    }

    let mut arg = None;

    if let PathArguments::AngleBracketed(args) = &segment.arguments
        && let Some(GenericArgument::Type(ty)) = args.args.last()
    {
        arg = type_names(ty).map(|(name, _)| name);
    }

    Some((segment.ident.to_string(), arg))
}

/// Returns the names of the macros.
pub fn macros() -> BTreeSet<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../decal-macros/src/lib.rs");
    let mut names = BTreeSet::new();

    for item in read(path).items {
        if let Item::Fn(item) = item
            && is_public(&item.vis)
        {
            names.insert(format!("decal::{}", item.sig.ident));
        }
    }

    names
}

/// Returns the builders of nodes with the capabilities that they implement.
pub fn builders() -> BTreeMap<String, BTreeSet<String>> {
    let mut builders: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

    for file in read_all(&source().join("builders"), is_json) {
        for item in file.items {
            if let Item::Impl(item) = item
                && let Some((name, _)) = &item.trait_
                && let Some((builder, _)) = type_names(&item.self_ty)
            {
                let name = name.segments.last().unwrap().ident.to_string();
                builders.entry(builder).or_default().insert(name);
            }
        }
    }

    builders.retain(|_, capabilities| capabilities.contains("Drawable"));
    builders
}

/// Returns the capabilities that have properties.
pub fn capabilities() -> BTreeSet<String> {
    let mut names = BTreeSet::new();

    for file in read_all(&source().join("capabilities"), is_json) {
        for item in file.items {
            if let Item::Trait(item) = item
                && item.ident != "Drawable"
            {
                names.insert(item.ident.to_string());
            }
        }
    }

    names
}
