//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/system.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.
//!
//! System level syscalls

use tap::prelude::*;
use wasm_bindgen::JsValue;

use crate::{
    errors::inv,
    silverbullet_plug_api::types::{
        index::{ReadWriteStatus, SyscallMeta},
        manifest::PartialCommandDef,
    },
    util::js_value_conv::{js_value_try_convert_from, js_value_try_convert_to},
};

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn invokeFunction(name: &str, args: &[JsValue]) -> JsValue;
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn invokeCommand(name: &str, opt_args: Option<Vec<String>>) -> JsValue;
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn listCommands() -> JsValue;
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn listSyscalls() -> Vec<JsValue>;
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn reloadPlugs();
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn loadPlug(path: &str);
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn unloadPlug(path: &str) -> bool;
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn getMode() -> String;
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn getURLPrefix() -> String;
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn getBaseURI() -> String;
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn getVersion() -> String;
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn getConfig(key: &str, defaultValue: Option<JsValue>) -> JsValue;
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn wipeClient(logout: bool);
    }
}

/**
 * Invoke a plug function
 * @param name a string representing the name of the function to invoke ("plug.functionName")
 * @param args arguments to pass to the function
 */
pub async fn invoke_function(name: &str, args: &[JsValue]) -> JsValue {
    imported::invokeFunction(name, args).await
}

/**
 * Invoke a client command by name
 * Note: only available on the client
 * @param name name of the command
 * @param args arguments to pass to the command
 */
pub async fn invoke_command(name: &str, opt_args: Option<Vec<String>>) -> JsValue {
    imported::invokeCommand(name, opt_args).await
}

/// Lists all commands available
pub async fn list_commands() -> PartialCommandDef {
    imported::listCommands()
        .await
        .pipe(|jv| inv(js_value_try_convert_from(&jv)))
}

/// Lists all syscalls available
pub async fn list_syscalls() -> Vec<SyscallMeta> {
    imported::listSyscalls()
        .await
        .into_iter()
        .map(|jv| inv(js_value_try_convert_from(&jv)))
        .collect::<Vec<_>>()
}

/**
 * Trigger a reload of all plugs
 */
pub async fn reload_plugs() {
    imported::reloadPlugs().await
}

/**
 * Load (or reload) a single plug from a space file path.
 */
pub async fn load_plug(path: &str) {
    imported::loadPlug(path).await
}

/**
 * Unload a plug previously loaded from the given space file path.
 * Returns true if a plug was unloaded.
 */
pub async fn unload_plug(path: &str) -> bool {
    imported::unloadPlug(path).await
}

/**
 * Returns the current mode of the system, either "ro" (read-only) or "rw" (read-write)
 */
pub async fn get_mode() -> ReadWriteStatus {
    imported::getMode()
        .await
        .parse::<ReadWriteStatus>()
        .pipe(inv)
}

/**
 * Returns the prefix set by SB_URL_PREFIX or "/" if the variable isn't set
 */
pub async fn get_urlprefix() -> String {
    imported::getURLPrefix().await
}
/**
 * Returns the base URI for this SilverBullet isntance
 */
pub async fn get_base_uri() -> String {
    imported::getBaseURI().await
}
/**
 * Returns the SilverBullet version
 */
pub async fn get_version() -> String {
    imported::getVersion().await
}

pub async fn get_config(key: &str, default_value: Option<JsValue>) -> JsValue {
    imported::getConfig(key, default_value).await
}

pub async fn wipe_client(logout: bool) {
    imported::wipeClient(logout).await
}
