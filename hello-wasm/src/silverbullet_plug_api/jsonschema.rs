//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/jsonschema.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.

use wasm_bindgen::JsValue;

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "jsonschema")]
        pub fn validateObject(
            schema: &JsValue,
            object: &JsValue,
        ) -> js_sys::Promise<Option<String>>;
        #[wasm_bindgen(js_namespace = "jsonschema")]
        pub fn validateSchema(schema: &JsValue) -> js_sys::Promise<Option<String>>;
    }
}

/**
 * Validates a JSON object against a JSON schema.
 * @param schema the JSON schema to validate against
 * @param object the JSON object to validate
 */
pub async fn validate_object(schema: &JsValue, object: &JsValue) -> Result<(), String> {
    match imported::validateObject(schema, object).await.unwrap() {
        Some(e) => Err(e),
        None => Ok(()),
    }
}
/**
 * Validates a JSON schema.
 * @param schema the JSON schema to validate
 * @returns an error message if the schema is invalid, or undefined if it is valid
 */
pub async fn validate_schema(schema: &JsValue) -> Result<(), String> {
    match imported::validateSchema(schema).await.unwrap() {
        Some(e) => Err(e),
        None => Ok(()),
    }
}
