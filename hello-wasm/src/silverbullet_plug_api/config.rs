//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/config.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.

use std::collections::HashMap;

use wasm_bindgen::JsValue;

use tap::prelude::*;

use crate::{
    errors::inv,
    silverbullet_plug_api::types::index::CategoryDefinition,
    util::js_value_conv::{js_value_try_convert_from, js_value_try_convert_to},
};

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "config")]
        pub fn get(path: Vec<String>, defaultValue: JsValue) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "config")]
        pub fn set(path: &str, value: JsValue) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "config")]
        pub fn insert(path: Vec<String>, value: JsValue) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "config")]
        pub fn has(path: Vec<String>) -> js_sys::Promise<bool>;
        #[wasm_bindgen(js_namespace = "config")]
        pub fn define(key: Vec<String>, schema: JsValue) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "config")]
        pub fn defineCategory(definition: JsValue) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "config")]
        pub fn getValues() -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "config")]
        pub fn getSchemas() -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "config")]
        pub fn getCategories() -> js_sys::Promise<JsValue>;
    }
}

/**
 * Gets a config value by path
 * @param path The path to get the value from, supports dot notation (e.g. "foo.bar.baz")
 * @param defaultValue The default value to return if the path doesn't exist
 * @returns The value at the path, or the default value
 */
pub async fn get(path: Vec<String>, default_value: JsValue) -> JsValue {
    imported::get(path, default_value).await.unwrap()
}
/**
 * Sets a config value by path
 * @param path The path to set the value at, supports dot notation (e.g. "foo.bar.baz")
 */
pub async fn set(path: &str, value: JsValue) {
    imported::set(path, value).await.unwrap()
}
/**
 * Inserts a config value into an array
 * @param path The path to insert at, supports dot notation (e.g. "foo.bar.baz")
 */
pub async fn insert(path: Vec<String>, value: JsValue) {
    imported::insert(path, value).await.unwrap()
}
/**
 * Checks if a config path exists.
 * @param path The path to check, supports dot notation (e.g. "foo.bar.baz")
 */
pub async fn has(path: Vec<String>) -> bool {
    imported::has(path).await.unwrap()
}

/**
 * Defines a JSON schema for a configuration key.
 * The schema will be used to validate values when setting this key.
 * @param key The configuration key to define a schema for, supports dot notation (e.g. "foo.bar.baz")
 * @param schema The JSON schema to validate against
 */
pub async fn define(key: Vec<String>, schema: JsValue) {
    imported::define(key, schema).await.unwrap()
}

/**
 * Defines (or updates) a UI category for the configuration manager. Categories
 * are referenced by name from a schema field's `ui.category` and are sorted in
 * ascending `order` (default 0); unknown categories fall to the bottom in
 * alphabetical order.
 */
pub async fn define_category(definition: CategoryDefinition) {
    imported::defineCategory(inv(js_value_try_convert_to(definition)))
        .await
        .unwrap()
}

/**
 * Gets all config values as a single object.
 */
pub async fn get_values() -> HashMap<String, JsValue> {
    imported::getValues().await.unwrap().pipe(|value: JsValue| {
        inv(js_value_try_convert_from::<HashMap<String, JsValue>>(
            &value,
        ))
    })
}

/**
 * Gets all defined config schemas.
 */
pub async fn get_schemas() -> HashMap<String, JsValue> {
    imported::getSchemas()
        .await
        .unwrap()
        .pipe(|value: JsValue| {
            inv(js_value_try_convert_from::<HashMap<String, JsValue>>(
                &value,
            ))
        })
}
/**
 * Gets all registered UI categories for the configuration manager.
 */
pub async fn get_categories() -> HashMap<String, CategoryDefinition> {
    imported::getCategories()
        .await
        .unwrap()
        .pipe(|value: JsValue| {
            inv(js_value_try_convert_from::<
                HashMap<String, CategoryDefinition>,
            >(&value))
        })
}
