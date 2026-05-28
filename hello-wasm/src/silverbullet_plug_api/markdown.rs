//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/markdown.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        /**
         * Parses a piece of markdown text into a ParseTree.
         * @param text the markdown text to parse
         * @returns a ParseTree representation of the markdown text
         */
        #[wasm_bindgen(js_namespace = "markdown")]
        pub async fn parseMarkdown(text: &str) -> JsValue;
        /**
         * Renders a ParseTree to markdown.
         * @param tree the parse tree
         * @returns the rendered markdown of a passed parse tree
         */
        #[wasm_bindgen(js_namespace = "markdown")]
        pub async fn renderParseTree(tree: JsValue) -> String;
        /**
         * Expands custom markdown Lua directives and transclusions into plain markdown
         * @param tree the parse tree
         * @returns the expaneded markdown
         */
        #[wasm_bindgen(js_namespace = "markdown")]
        pub async fn expandMarkdown(tree: JsValue) -> JsValue;
        /**
         * Renders markdown text to HTML.
         * @param markdownText the markdown text to render
         * @returns HTML representation of the markdown
         */
        #[wasm_bindgen(js_namespace = "markdown")]
        pub async fn markdownToHtml(markdownText: &str) -> String;
    }
}
