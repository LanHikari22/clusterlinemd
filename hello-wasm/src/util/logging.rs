#![allow(dead_code)]

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = "console")]
        pub fn log(s: &str);
    }
}

pub fn console_log(s: &str) {
    imported::log(s);
}