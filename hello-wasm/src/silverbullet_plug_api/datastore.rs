//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/datastore.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.
//!
//! Exposes a key value story with query capabilities.

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        /**
         * Sets a value in the key value store.
         * @param key the key to set
         * @param value the value to set
         */
        #[wasm_bindgen(js_namespace = "datastore")]
        pub async fn set(key: Vec<String>, value: &JsValue);
        /**
         * Sets multiple values in the key value store.
         * @param kvs the key value pairs to set
         */
        #[wasm_bindgen(js_namespace = "datastore")]
        pub async fn batchSet(kvs: &[JsValue]);
        /**
         * Gets a value from the key value store.
         * @param key the key to get
         * @returns the value associated with the key (or undefined if not found)
         */
        #[wasm_bindgen(js_namespace = "datastore")]
        pub async fn get(key: Vec<String>) -> Option<JsValue>;
        /**
         * Gets multiple values from the key value store.
         * @param keys the keys to get
         * @returns the values associated with the keys (or undefined if not found)
         */
        #[wasm_bindgen(js_namespace = "datastore")]
        pub async fn batchGet(keys: &[JsValue]) -> Vec<JsValue>;
        /**
         * Deletes a value from the key value store.
         * @param key the key to delete
         */
        #[wasm_bindgen(js_namespace = "datastore")]
        pub async fn del(key: Vec<String>);
        /**
         * Deletes multiple values from the key value store.
         * @param keys the keys to delete
         */
        #[wasm_bindgen(js_namespace = "datastore")]
        pub async fn batchDel(keys: &[JsValue]);
        #[wasm_bindgen(js_namespace = "datastore")]
        pub async fn query(options: JsValue) -> Vec<JsValue>;
        #[wasm_bindgen(js_namespace = "datastore")]
        pub async fn queryLua(
            prefix: Vec<String>,
            query: JsValue,
            opt_scope_variables: Option<JsValue>,
        ) -> Vec<JsValue>;
        #[wasm_bindgen(js_namespace = "datastore")]
        pub async fn batchDeletePrefix(prefix: Vec<String>);
        #[wasm_bindgen(js_namespace = "datastore")]
        pub async fn queryDelete(query: JsValue, opt_variables: Option<JsValue>);
        #[wasm_bindgen(js_namespace = "datastore")]
        pub async fn listFunctions() -> Vec<String>;
    }
}
