//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/asset.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        /**
         * Reads an asset embedded in a plug (via the `assets` field in the plug manifest).
         * @param plugName name of the plug to read asset from
         * @param name name of the asset to read
         * @param encoding either "utf8" or "dataurl"
         * @returns the content of the asset in the requested encoding
         */
        #[wasm_bindgen(js_namespace = "asset")]
        pub async fn readAsset(plugName: &str, name: &str, encoding: &str);

        #[wasm_bindgen(js_namespace = "asset")]
        pub async fn listFiles(plugName: &str) -> Vec<JsValue>;

        #[wasm_bindgen(js_namespace = "asset")]
        pub async fn getFileMeta(plugName: &str, name: &str) -> JsValue;
    }
}
