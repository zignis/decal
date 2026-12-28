use super::{
    to_cached_image,
    warn_on_failure,
};
use crate::layout::{
    CachedImage,
    ImageOptions,
};
use js_sys::{
    Function,
    Promise,
    Reflect,
    Uint8Array,
};
use std::sync::Arc;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::Response;

/// Fetches an image from a URL asynchronously (for WASM). The options are not
/// used as the browser controls timeouts.
pub(crate) async fn fetch_image_async(href: &str, _: &ImageOptions<'_>) -> Option<CachedImage> {
    warn_on_failure(href, try_fetch_image_async(href).await)
}

/// Fetches an image from the given URL asynchronously.
async fn try_fetch_image_async(href: &str) -> Option<CachedImage> {
    let res_value = JsFuture::from(global_fetch(href)?).await.ok()?;
    let res: Response = res_value.dyn_into().ok()?;

    if !res.ok() {
        return None;
    }

    let buf = JsFuture::from(res.array_buffer().ok()?).await.ok()?;
    to_cached_image(Arc::new(Uint8Array::new(&buf).to_vec()))
}

/// Calls the global `fetch` function of a page / worker.
fn global_fetch(href: &str) -> Option<Promise> {
    let global = js_sys::global();
    let fetch: Function = Reflect::get(&global, &"fetch".into())
        .ok()?
        .dyn_into()
        .ok()?;
    fetch.call1(&global, &href.into()).ok()?.dyn_into().ok()
}
