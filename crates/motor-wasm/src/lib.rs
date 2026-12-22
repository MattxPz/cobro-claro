use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen]
pub fn saludo() -> String {
    motor::saludo()
}
