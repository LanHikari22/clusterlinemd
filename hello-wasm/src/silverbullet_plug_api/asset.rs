//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/asset.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.

use std::convert::TryInto;

use crate::{
    errors::inv, silverbullet_plug_api::types::index::{AssetEncoding, FileMeta}, util::js_value_conv::as_str_lower
};

use tap::prelude::*;

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "asset")]
        pub async fn readAsset(plugName: &str, name: &str, encoding: &str);

        #[wasm_bindgen(js_namespace = "asset")]
        pub async fn listFiles(plugName: &str) -> Vec<JsValue>;

        #[wasm_bindgen(js_namespace = "asset")]
        pub async fn getFileMeta(plugName: &str, name: &str) -> JsValue;
    }
}

/**
 * Reads an asset embedded in a plug (via the `assets` field in the plug manifest).
 * @param plugName name of the plug to read asset from
 * @param name name of the asset to read
 * @param encoding either utf8 or dataurl
 * @returns the content of the asset in the requested encoding
 */
pub async fn read_asset(plug_name: &str, name: &str, encoding: AssetEncoding) {
    imported::readAsset(plug_name, name, &as_str_lower(encoding)).await
}

pub async fn list_files(plug_name: &str) -> Vec<FileMeta> {
    imported::listFiles(plug_name)
        .await
        .into_iter()
        .map(|jv| inv(TryInto::<FileMeta>::try_into(&jv)))
        .collect::<Vec<_>>()
}

pub async fn get_file_meta(plug_name: &str, name: &str) -> FileMeta {
    imported::getFileMeta(plug_name, name)
        .await
        .pipe(|jv| inv(TryInto::<FileMeta>::try_into(&jv)))
}
