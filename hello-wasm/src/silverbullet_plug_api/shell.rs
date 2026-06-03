//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/shell.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.

use tap::prelude::*;

use crate::{errors::inv, silverbullet_plug_api::types::index::RunData, util::js_value_conv::js_value_try_convert_from};

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        /**
         * Runs a shell command.
         * @param cmd the command to run
         * @param args the arguments to pass to the command
         * @param stdin optional string to pass as stdin to the command
         * @returns the stdout, stderr, and exit code of the command
         */
        #[wasm_bindgen(js_namespace = "shell")]
        pub async fn run(cmd: &str, args: Vec<String>, opt_stdin: Option<String>) -> JsValue;
    }
}


/**
 * Runs a shell command.
 * @param cmd the command to run
 * @param args the arguments to pass to the command
 * @param stdin optional string to pass as stdin to the command
 * @returns the stdout, stderr, and exit code of the command
 */
pub async fn run(cmd: &str, args: Vec<String>, opt_stdin: Option<String>) -> RunData {
    imported::run(cmd, args, opt_stdin).await
        .pipe(|jv| inv(js_value_try_convert_from(&jv)))
}