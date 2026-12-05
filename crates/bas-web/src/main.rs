use wasm_bindgen::prelude::wasm_bindgen;

#[allow(clippy::main_recursion)]
#[wasm_bindgen(start, js_name = "__bas_start")]
pub fn main() {
    console_error_panic_hook::set_once();
    leptos::mount_to_body(bas_web::App);
}
