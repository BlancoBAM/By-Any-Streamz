use leptos::*;

mod api;
mod components;
mod js;
mod types;
mod ui;
mod pages;

pub use components::App;
pub use ui::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "Hls"])]
    pub type Hls;
    
    #[wasm_bindgen(static_method_of = Hls, js_name = "isSupported")]
    pub fn is_supported() -> bool;
    
    #[wasm_bindgen(constructor)]
    pub fn new() -> Hls;
    
    #[wasm_bindgen(method, js_name = "loadSource")]
    pub fn load_source(this: &Hls, url: &str);
    
    #[wasm_bindgen(method, js_name = "attachMedia")]
    pub fn attach_media(this: &Hls, media: &web_sys::HtmlVideoElement);
    
    #[wasm_bindgen(method, js_name = "on")]
    pub fn on(this: &Hls, event: &str, callback: &js_sys::Function);
    
    #[wasm_bindgen(method, js_name = "destroy")]
    pub fn destroy(this: &Hls);
}

#[cfg(not(target_arch = "wasm32"))]
mod hls_stub {
    pub type Hls = ();
    pub fn is_supported() -> bool { false }
    pub fn new() -> Hls { () }
    pub fn load_source(_: &Hls, _: &str) {}
    pub fn attach_media(_: &Hls, _: &web_sys::HtmlVideoElement) {}
    pub fn on(_: &Hls, _: &str, _: &js_sys::Function) {}
    pub fn destroy(_: Hls) {}
}

#[cfg(not(target_arch = "wasm32"))]
pub use hls_stub::{Hls, is_supported, new, load_source, attach_media, on};

#[cfg(target_arch = "wasm32")]
pub use self::{Hls, is_supported, new, load_source, attach_media, on};

pub fn main() {
    console_error_panic_hook::set_once();
    leptos::mount_to_body(App);
}