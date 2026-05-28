//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/shell.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.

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
