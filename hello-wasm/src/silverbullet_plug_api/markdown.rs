//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/markdown.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.

use crate::{
    errors::inv,
    silverbullet_plug_api::types::index::{
        parse_tree_from_js_value, parse_tree_to_js_value, ParseTree,
        INVARIANT_JS_VALUE_CONVESION_TRACKS_EXPECTED_TS_SCHEMA,
    },
};

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "markdown")]
        pub fn parseMarkdown(text: &str) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "markdown")]
        pub fn renderParseTree(tree: JsValue) -> js_sys::Promise<String>;
        #[wasm_bindgen(js_namespace = "markdown")]
        pub fn expandMarkdown(tree: JsValue) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "markdown")]
        pub fn markdownToHtml(markdownText: &str) -> js_sys::Promise<String>;
    }
}

/// Parses a piece of markdown text into a ParseTree. Returns a list of the nodes, with the 0th
/// entry being the root. Indices within the nodes refer to the list indices.
///
/// `lim` is the recursion limit. Returns Err(()) if exceeded.
pub async fn parse_markdown(text: &str, lim: usize) -> Result<Vec<ParseTree>, ()> {
    let jv = imported::parseMarkdown(text).await.unwrap();

    let mut mut_nodes = vec![];

    if let Err(e) = parse_tree_from_js_value(&jv, lim, 0, &mut mut_nodes, None) {
        match e {
            crate::errors::JsValueTryConvertFromError::HitRecursionLimit { .. } => return Err(()),
            _ => panic!("{}", INVARIANT_JS_VALUE_CONVESION_TRACKS_EXPECTED_TS_SCHEMA),
        }
    }

    Ok(mut_nodes)
}

/// Renders a ParseTree to markdown.
pub async fn render_parse_tree(tree: &[ParseTree]) -> String {
    let raw_tree = inv(parse_tree_to_js_value(tree));

    imported::renderParseTree(raw_tree).await.unwrap()
}

/// Expands custom markdown Lua directives and transclusions into plain markdown
///
/// `lim` is the recursion limit. Returns Err(()) if exceeded.
pub async fn expand_markdown(tree: &[ParseTree], lim: usize) -> Result<Vec<ParseTree>, ()> {
    let raw_tree = inv(parse_tree_to_js_value(tree));

    let jv = imported::expandMarkdown(raw_tree).await.unwrap();

    let mut mut_nodes = vec![];

    if let Err(e) = parse_tree_from_js_value(&jv, lim, 0, &mut mut_nodes, None) {
        match e {
            crate::errors::JsValueTryConvertFromError::HitRecursionLimit { .. } => return Err(()),
            _ => panic!("{}", INVARIANT_JS_VALUE_CONVESION_TRACKS_EXPECTED_TS_SCHEMA),
        }
    }

    Ok(mut_nodes)
}

/// Renders markdown text to HTML.
///
/// Returns HTML representation of the markdown
pub async fn markdown_to_html(markdown_text: &str) -> String {
    imported::markdownToHtml(markdown_text).await.unwrap()
}
