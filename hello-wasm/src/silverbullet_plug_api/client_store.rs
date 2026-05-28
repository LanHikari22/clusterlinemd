//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/client_store.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        /**
         * Sets a value in the client store.
         * @param key the key to set
         * @param value the value to set
         */
        #[wasm_bindgen(js_namespace = "client_store")]
        pub async fn set(key: &str, value: JsValue);

        /**
         * Gets a value from the client store.
         * @param key the key to get
         */
        #[wasm_bindgen(js_namespace = "client_store")]
        pub async fn get(key: &str) -> JsValue;

        /**
         * Deletes a value from the client store.
         * @param key the key to delete
         */
        #[wasm_bindgen(js_namespace = "client_store")]
        pub async fn del(key: &str);

    }
}
