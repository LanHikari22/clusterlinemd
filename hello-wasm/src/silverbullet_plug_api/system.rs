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
    util::js_value_conv::js_value_try_convert_from,
};

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "system")]
        pub fn invokeFunction(name: &str, args: &[JsValue]) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "system")]
        pub fn invokeCommand(name: &str, opt_args: Option<Vec<String>>)
            -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "system")]
        pub fn listCommands() -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "system")]
        pub fn listSyscalls() -> js_sys::Promise<Vec<JsValue>>;
        #[wasm_bindgen(js_namespace = "system")]
        pub fn reloadPlugs() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "system")]
        pub fn loadPlug(path: &str) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "system")]
        pub fn unloadPlug(path: &str) -> js_sys::Promise<bool>;
        #[wasm_bindgen(js_namespace = "system")]
        pub fn getMode() -> js_sys::Promise<String>;
        #[wasm_bindgen(js_namespace = "system")]
        pub fn getURLPrefix() -> js_sys::Promise<String>;
        #[wasm_bindgen(js_namespace = "system")]
        pub fn getBaseURI() -> js_sys::Promise<String>;
        #[wasm_bindgen(js_namespace = "system")]
        pub fn getVersion() -> js_sys::Promise<String>;
        #[wasm_bindgen(js_namespace = "system")]
        pub fn getConfig(key: &str, defaultValue: Option<JsValue>) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "system")]
        pub fn wipeClient(logout: bool) -> js_sys::Promise<()>;
    }
}

/**
 * Invoke a plug function
 * @param name a string representing the name of the function to invoke ("plug.functionName")
 * @param args arguments to pass to the function
 */
pub async fn invoke_function(name: &str, args: &[JsValue]) -> JsValue {
    imported::invokeFunction(name, args).await.unwrap()
}

/**
 * Invoke a client command by name
 * Note: only available on the client
 * @param name name of the command
 * @param args arguments to pass to the command
 */
pub async fn invoke_command(name: &str, opt_args: Option<Vec<String>>) -> JsValue {
    imported::invokeCommand(name, opt_args).await.unwrap()
}

/// Lists all commands available
pub async fn list_commands() -> PartialCommandDef {
    imported::listCommands()
        .await
        .unwrap()
        .pipe(|jv| inv(js_value_try_convert_from(&jv)))
}

/// Lists all syscalls available
pub async fn list_syscalls() -> Vec<SyscallMeta> {
    imported::listSyscalls()
        .await
        .unwrap()
        .into_iter()
        .map(|jv| inv(js_value_try_convert_from(&jv)))
        .collect::<Vec<_>>()
}

/**
 * Trigger a reload of all plugs
 */
pub async fn reload_plugs() {
    imported::reloadPlugs().await.unwrap()
}

/**
 * Load (or reload) a single plug from a space file path.
 */
pub async fn load_plug(path: &str) {
    imported::loadPlug(path).await.unwrap()
}

/**
 * Unload a plug previously loaded from the given space file path.
 * Returns true if a plug was unloaded.
 */
pub async fn unload_plug(path: &str) -> bool {
    imported::unloadPlug(path).await.unwrap()
}

/**
 * Returns the current mode of the system, either "ro" (read-only) or "rw" (read-write)
 */
pub async fn get_mode() -> ReadWriteStatus {
    imported::getMode()
        .await
        .unwrap()
        .parse::<ReadWriteStatus>()
        .pipe(inv)
}

/**
 * Returns the prefix set by SB_URL_PREFIX or "/" if the variable isn't set
 */
pub async fn get_urlprefix() -> String {
    imported::getURLPrefix().await.unwrap()
}
/**
 * Returns the base URI for this SilverBullet isntance
 */
pub async fn get_base_uri() -> String {
    imported::getBaseURI().await.unwrap()
}
/**
 * Returns the SilverBullet version
 */
pub async fn get_version() -> String {
    imported::getVersion().await.unwrap()
}

pub async fn get_config(key: &str, default_value: Option<JsValue>) -> JsValue {
    imported::getConfig(key, default_value).await.unwrap()
}

pub async fn wipe_client(logout: bool) {
    imported::wipeClient(logout).await.unwrap()
}
