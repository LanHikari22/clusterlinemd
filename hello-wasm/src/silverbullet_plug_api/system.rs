//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/system.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        /**
         * Invoke a plug function
         * @param name a string representing the name of the function to invoke ("plug.functionName")
         * @param args arguments to pass to the function
         * @returns
         */
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn invokeFunction(name: &str, args: &[JsValue]) -> JsValue;
        /**
         * Invoke a client command by name
         * Note: only available on the client
         * @param name name of the command
         * @param args arguments to pass to the command
         */
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn invokeCommand(name: &str, opt_args: Option<Vec<String>>) -> JsValue;
        /**
         * Lists all commands available
         */
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn listCommands() -> JsValue;
        /**
         * Lists all syscalls available
         */
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn listSyscalls() -> Vec<JsValue>;
        /**
         * Trigger a reload of all plugs
         */
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn reloadPlugs();
        /**
         * Load (or reload) a single plug from a space file path.
         */
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn loadPlug(path: &str);
        /**
         * Unload a plug previously loaded from the given space file path.
         * Returns true if a plug was unloaded.
         */
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn unloadPlug(path: &str) -> bool;
        /**
         * Returns the current mode of the system, either "ro" (read-only) or "rw" (read-write)
         */
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn getMode() -> String;
        /**
         * Returns the prefix set by SB_URL_PREFIX or "/" if the variable isn't set
         */
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn getURLPrefix() -> JsValue;
        /**
         * Returns the base URI for this SilverBullet isntance
         */
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn getBaseURI() -> JsValue;
        /**
         * Returns the SilverBullet version
         */
        #[wasm_bindgen(js_namespace = "system")]
        pub async fn getVersion() -> JsValue;

        #[wasm_bindgen(js_namespace = "system")]
        pub async fn getConfig(key: &str, defaultValue: Option<JsValue>) -> JsValue;

        #[wasm_bindgen(js_namespace = "system")]
        pub async fn wipeClient(logout: bool);
    }
}
