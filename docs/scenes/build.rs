use std::{
    env,
    fmt::Write,
    fs,
    path::{
        Path,
        PathBuf,
    },
};

// wraps every snippet in `/snippets` into a fn returning a `Scene`

fn main() {
    let dir = Path::new("../snippets");
    println!("cargo:rerun-if-changed={}", dir.display());

    let mut paths: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    paths.sort();

    let mut fns = String::new();
    let mut list = String::from("pub const SCENES: &[(&str, fn() -> Scene)] = &[\n");

    for path in &paths {
        println!("cargo:rerun-if-changed={}", path.display());
        let name = path.file_stem().unwrap().to_string_lossy();
        let mut body = fs::read_to_string(path).unwrap();

        if path.extension().is_some_and(|ext| ext == "json") {
            body = format!("serde_json::from_str({body:?}).unwrap()");
        }

        let ident = format!("scene_{}", name.replace('-', "_"));
        writeln!(fns, "fn {ident}() -> Scene {{\n{body}\n}}\n").unwrap();
        writeln!(list, r#"("{name}", {ident}),"#).unwrap();
    }

    list += "];\n";

    let dest = Path::new(&env::var("OUT_DIR").unwrap()).join("scenes.rs");
    fs::write(dest, fns + &list).unwrap();
}
