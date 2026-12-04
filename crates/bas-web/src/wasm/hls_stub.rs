use js_sys;
use web_sys;

pub struct Hls;

pub fn is_supported() -> bool {
    false
}
pub fn new() -> Option<Hls> {
    Some(Hls)
}
pub fn load_source(_: &Hls, _: &str) {}
pub fn attach_media(_: &Hls, _: &web_sys::HtmlVideoElement) {}
pub fn on_event(_: &Hls, _: &str, _: &js_sys::Function) {}
pub fn destroy(_: &Hls) {}
