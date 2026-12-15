//! short cfg aliases for the image fetching backends

use std::env;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!(
        "cargo::rustc-check-cfg=cfg(fetch_sync, fetch_async, native_fetch_async, native_fetch, fetch_any)"
    );

    let wasm = env::var("CARGO_CFG_TARGET_ARCH").is_ok_and(|arch| arch == "wasm32");
    let fetch = env::var_os("CARGO_FEATURE_FETCH").is_some();
    let fetch_async = env::var_os("CARGO_FEATURE_FETCH_ASYNC").is_some();

    let aliases = [
        // blocking fetch with `ureq`
        ("fetch_sync", !wasm && fetch),
        // async fetch with the browser `fetch` api or `reqwest`
        ("fetch_async", wasm || fetch_async),
        // async fetch with `reqwest`
        ("native_fetch_async", !wasm && fetch_async),
        // any fetch outside of the browser
        ("native_fetch", !wasm && (fetch || fetch_async)),
        // any fetch backend
        ("fetch_any", wasm || fetch || fetch_async),
    ];

    for (name, enabled) in aliases {
        if enabled {
            println!("cargo::rustc-cfg={name}");
        }
    }
}
