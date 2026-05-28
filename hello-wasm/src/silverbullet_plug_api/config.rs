//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/config.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        /**
         * Gets a config value by path
         * @param path The path to get the value from
         * @param defaultValue The default value to return if the path doesn't exist
         * @returns The value at the path, or the default value
         */
        #[wasm_bindgen(js_namespace = "config")]
        pub async fn get(path: JsValue, defaultValue: JsValue) -> JsValue;
        /**
         * Sets a config value by path
         * @param path The path to set the value at
         * @param value The value to set
         */
        #[wasm_bindgen(js_namespace = "config")]
        pub async fn set(path: &str, value: JsValue);
        /**
         * Inserts a config value into an array
         */
        #[wasm_bindgen(js_namespace = "config")]
        pub async fn insert(path: JsValue, value: JsValue);
        /**
         * Checks if a config path exists.
         * @param path The path to check
         */
        #[wasm_bindgen(js_namespace = "config")]
        pub async fn has(path: &str) -> bool;

        /**
         * Defines a JSON schema for a configuration key.
         * The schema will be used to validate values when setting this key.
         * @param key The configuration key to define a schema for
         * @param schema The JSON schema to validate against
         */
        #[wasm_bindgen(js_namespace = "config")]
        pub async fn define(key: &str, schema: JsValue);

        /**
         * Defines (or updates) a UI category for the configuration manager. Categories
         * are referenced by name from a schema field's `ui.category` and are sorted in
         * ascending `order` (default 0); unknown categories fall to the bottom in
         * alphabetical order.
         */
        #[wasm_bindgen(js_namespace = "config")]
        pub async fn defineCategory(definition: JsValue);

        /**
         * Gets all config values as a single object.
         */
        #[wasm_bindgen(js_namespace = "config")]
        pub async fn getValues() -> JsValue;

        /**
         * Gets all defined config schemas.
         */
        #[wasm_bindgen(js_namespace = "config")]
        pub async fn getSchemas() -> JsValue;
        /**
         * Gets all registered UI categories for the configuration manager.
         */
        #[wasm_bindgen(js_namespace = "config")]
        pub async fn getCategories() -> JsValue;
    }
}
