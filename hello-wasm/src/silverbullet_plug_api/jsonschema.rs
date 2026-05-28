//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/jsonschema.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        /**
         * Validates a JSON object against a JSON schema.
         * @param schema the JSON schema to validate against
         * @param object the JSON object to validate
         * @returns an error message if the object is invalid, or undefined if it is valid
         */
        #[wasm_bindgen(js_namespace = "jsonschema")]
        pub async fn validateObject(schema: &JsValue, object: &JsValue) -> Option<String>;
        /**
         * Validates a JSON schema.
         * @param schema the JSON schema to validate
         * @returns an error message if the schema is invalid, or undefined if it is valid
         */
        #[wasm_bindgen(js_namespace = "jsonschema")]
        pub async fn validateSchema(schema: &JsValue) -> Option<String>;
    }
}
