//wasm\wasm-mini-server\src\lib.rs
pub mod db;
pub mod messenger;
pub mod notes;
pub mod p2p_bridge;

use wasm_bindgen::prelude::*;

pub trait ToJsResult<T> {
    fn to_js(self) -> Result<T, JsValue>;
}

impl<T, E: std::fmt::Display> ToJsResult<T> for Result<T, E> {
    fn to_js(self) -> Result<T, JsValue> {
        self.map_err(|e| JsValue::from_str(&e.to_string()))
    }
}

#[wasm_bindgen(start)]
pub fn main_js() -> Result<(), JsValue> {
    console_error_panic_hook::set_once();
    
    web_sys::console::log_1(&"Wasm Mini Server Initialized".into());

    Ok(())
}