use std::{
    env,
    fmt::Write,
    fs,
    path::Path,
};

// wraps every snippet in `/snippets` into a fn returning a `Scene`

fn main() {
    let dir = Path::new("../snippets");
    println!("cargo:rerun-if-changed={}", dir.display());

    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .map(|path| path.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    names.sort();

    let mut out = String::new();

    for name in &names {
        let path = dir.join(format!("{name}.rs"));
        println!("cargo:rerun-if-changed={}", path.display());
        let body = fs::read_to_string(&path).unwrap();
        let ident = name.replace('-', "_");
        out += &format!("fn scene_{ident}() -> Scene {{\n{body}\n}}\n\n");
    }

    out += "pub const SCENES: &[(&str, fn() -> Scene)] = &[\n";
    for name in &names {
        writeln!(out, r#"("{name}", scene_{}),"#, name.replace('-', "_")).unwrap();
    }
    out += "];\n";

    let dest = Path::new(&env::var("OUT_DIR").unwrap()).join("scenes.rs");
    fs::write(dest, out).unwrap();
}
