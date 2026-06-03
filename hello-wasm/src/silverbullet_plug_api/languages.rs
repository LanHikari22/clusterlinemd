//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/languages.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.

use tap::prelude::*;
use crate::silverbullet_plug_api::types::index::{INVARIANT_JS_VALUE_CONVESION_TRACKS_EXPECTED_TS_SCHEMA, ParseTree, parse_tree_from_js_value};

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "languages")]
        pub async fn parseLanguage(language: &str, code: &str) -> JsValue;

        /**
         * Lists all supported languages in fenced code blocks
         */
        #[wasm_bindgen(js_namespace = "languages")]
        pub async fn listLanguages() -> Vec<String>;
    }
}


/// Parses a piece of code using any of the supported SB languages, see `common/languages.ts` for a list.
/// 
/// `lim` is the maximum recursion limit. If exceeded, this will yield an error.
/// 
/// Index 0 corresponds to the root of the tree,  and indices in the data structure correspond 
/// to the indices of the ok reslt vector.
pub async fn parse_language<'a>(language: &str, code: &str, lim: usize) -> Result<Vec<ParseTree>, ()> {
    let mut mut_nodes = vec![];

    imported::parseLanguage(language, code).await
        .pipe(|v| parse_tree_from_js_value(&v, lim, 0, &mut mut_nodes, None))
        .pipe(|res| {
            match res {
                Ok(_) => Ok(mut_nodes),
                Err(e) => match e {
                    crate::errors::JsValueTryConvertFromError::HitRecursionLimit { .. } => {
                        Err(())
                    },
                    _ => panic!(INVARIANT_JS_VALUE_CONVESION_TRACKS_EXPECTED_TS_SCHEMA),
                },
            }
        })
}

/**
 * Lists all supported languages in fenced code blocks
 */
pub async fn list_languages() -> Vec<String> {
    imported::listLanguages().await
}