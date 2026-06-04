//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/client_store.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.
//!
//! Implements a very simple (string) key value store for the client.
//! Generally should only be used to set some client-specific states, such as preferences.

use wasm_bindgen::prelude::*;

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "client_store")]
        pub fn set(key: &str, value: JsValue) -> js_sys::Promise<()>;

        #[wasm_bindgen(js_namespace = "client_store")]
        pub fn get(key: &str) -> js_sys::Promise<JsValue>;

        #[wasm_bindgen(js_namespace = "client_store")]
        pub fn del(key: &str) -> js_sys::Promise<()>;
    }
}

/**
 * Sets a value in the client store.
 * @param key the key to set
 * @param value the value to set
 */
pub async fn set(key: &str, value: JsValue) {
    imported::set(key, value).await.unwrap()
}

/**
 * Gets a value from the client store.
 * @param key the key to get
 */
pub async fn get(key: &str) -> JsValue {
    imported::get(key).await.unwrap()
}

/**
 * Deletes a value from the client store.
 * @param key the key to delete
 */
pub async fn del(key: &str) {
    imported::del(key).await.unwrap()
}
