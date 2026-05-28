//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/languages.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        /**
         * Parses a piece of code using any of the supported SB languages, see `common/languages.ts` for a list
         * @param language the language to parse
         * @param code the code to parse
         */
        #[wasm_bindgen(js_namespace = "languages")]
        pub async fn parseLanguage(language: &str, code: &str) -> JsValue;

        /**
         * Lists all supported languages in fenced code blocks
         */
        #[wasm_bindgen(js_namespace = "languages")]
        pub async fn listLanguages() -> Vec<JsValue>;
    }
}
