use js_sys;
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::*;
use web_sys;

/// HLS.js bindings - accessed dynamically via js_sys
pub struct Hls {
    inner: js_sys::Object,
}

impl Hls {
    pub fn is_supported() -> bool {
        js_sys::Reflect::get(&js_sys::global(), &"Hls".into())
            .ok()
            .and_then(|hls| js_sys::Reflect::get(&hls, &"isSupported".into()).ok())
            .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
            .and_then(|f| f.call0(&JsValue::NULL).ok())
            .and_then(|r| r.as_bool())
            .unwrap_or(false)
    }

    pub fn new() -> Option<Self> {
        js_sys::Reflect::get(&js_sys::global(), &"Hls".into())
            .ok()
            .and_then(|hls| hls.dyn_into::<js_sys::Object>().ok())
            .map(|inner| Self { inner })
    }

    pub fn load_source(&self, url: &str) {
        let _ = js_sys::Reflect::get(&self.inner, &"loadSource".into())
            .ok()
            .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
            .map(|f| f.call1(&self.inner, &JsValue::from_str(url)));
    }

    pub fn attach_media(&self, media: &web_sys::HtmlVideoElement) {
        let _ = js_sys::Reflect::get(&self.inner, &"attachMedia".into())
            .ok()
            .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
            .map(|f| f.call1(&self.inner, media));
    }

    pub fn on_event(&self, event: &str, callback: &js_sys::Function) {
        let _ = js_sys::Reflect::get(&self.inner, &"on".into())
            .ok()
            .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
            .map(|f| f.call2(&self.inner, &JsValue::from_str(event), callback));
    }

    pub fn destroy(&self) {
        let _ = js_sys::Reflect::get(&self.inner, &"destroy".into())
            .ok()
            .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
            .map(|f| f.call0(&self.inner));
    }
}

pub fn is_supported() -> bool {
    Hls::is_supported()
}

pub fn new() -> Option<Hls> {
    Hls::new()
}

pub fn load_source(hls: &Hls, url: &str) {
    hls.load_source(url);
}

pub fn attach_media(hls: &Hls, media: &web_sys::HtmlVideoElement) {
    hls.attach_media(media);
}

pub fn on_event(hls: &Hls, event: &str, callback: &js_sys::Function) {
    hls.on_event(event, callback);
}

pub fn destroy(hls: &Hls) {
    hls.destroy();
}
