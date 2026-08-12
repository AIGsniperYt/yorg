use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn version() -> String {
    String::from("0.1.0")
}