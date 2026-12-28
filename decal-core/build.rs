//! short cfg aliases for the image fetching backends

use std::env;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rustc-check-cfg=cfg(fetch_sync, fetch_any)");

    let wasm = env::var("CARGO_CFG_TARGET_ARCH").is_ok_and(|arch| arch == "wasm32");
    let fetch_sync = !wasm && env::var_os("CARGO_FEATURE_FETCH").is_some();
    let fetch_async = env::var_os("CARGO_FEATURE_FETCH_ASYNC").is_some();

    let aliases = [
        // blocking fetch with `ureq`
        ("fetch_sync", fetch_sync),
        // any fetch backend
        ("fetch_any", fetch_sync || fetch_async),
    ];

    for (name, enabled) in aliases {
        if enabled {
            println!("cargo::rustc-cfg={name}");
        }
    }
}
