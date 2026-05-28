//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/lua.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "lua")]
        pub async fn parse(code: &str) -> JsValue;

        #[wasm_bindgen(js_namespace = "lua")]
        pub async fn parseExpression(expression: &str) -> JsValue;

        #[wasm_bindgen(js_namespace = "lua")]
        pub async fn evalExpression(expression: &str) -> JsValue;

    }
}
