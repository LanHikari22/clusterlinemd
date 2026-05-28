//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/index.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.
//!
//! Exposes the SilverBullet object indexing system

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        /**
         * Indexes objects for a specific page
         * @param page - The page identifier where objects will be indexed
         * @param objects - Array of objects to be indexed
         */
				#[wasm_bindgen(js_namespace = "index")]
        pub async fn indexObjects(page: &str, objects: Vec<JsValue>);

				#[wasm_bindgen(js_namespace = "index")]
        pub async fn validateObjects(page: &str, objects: Vec<JsValue>) -> Option<JsValue>;

        /**
         * Run the full indexing pipeline (validation, multi-tag expansion,
         * the tag they're indexed under. Read-only — no DB writes.
         */
				#[wasm_bindgen(js_namespace = "index")]
        pub async fn previewProcessedObjects(page: &str, objects: Vec<JsValue>) -> Vec<JsValue>;

        /**
         * Returns objects carrying the given tag as a query collection.
         */
				#[wasm_bindgen(js_namespace = "index")]
        pub async fn objects(tagName: &str) -> JsValue;

        /**
         * Returns all pages (optionally filtered by an additional tag) as a query collection.
         */
				#[wasm_bindgen(js_namespace = "index")]
        pub async fn pages(opt_tag_name: Option<String>) -> JsValue;

        /**
         * Returns all sub-pages of the given page (pages whose name starts with `<pageName>/`)
         * as a query collection.
         */
				#[wasm_bindgen(js_namespace = "index")]
        pub async fn subPages(pageName: &str) -> JsValue;

        /**
         * Returns all documents as a query collection.
         */
				#[wasm_bindgen(js_namespace = "index")]
        pub async fn documents() -> JsValue;

        /**
         * Returns all links as a query collection.
         */
				#[wasm_bindgen(js_namespace = "index")]
        pub async fn links() -> JsValue;

        /**
         * Returns all tasks (optionally filtered by an additional tag) as a query collection.
         */
				#[wasm_bindgen(js_namespace = "index")]
        pub async fn tasks(opt_tag_name: Option<String>) -> JsValue;

        /**
         * Returns all headers (optionally filtered by an additional tag) as a query collection.
         */
				#[wasm_bindgen(js_namespace = "index")]
        pub async fn headers(opt_tag_name: Option<String>) -> JsValue;

        /**
         * Returns all list items (optionally filtered by an additional tag) as a query collection.
         */
				#[wasm_bindgen(js_namespace = "index")]
        pub async fn items(opt_tag_name: Option<String>) -> JsValue;

        /**
         * Returns all paragraphs (optionally filtered by an additional tag) as a query collection.
         */
				#[wasm_bindgen(js_namespace = "index")]
        pub async fn paragraphs(opt_tag_name: Option<String>) -> JsValue;

        /**
         * Returns all tables (optionally filtered by an additional tag) as a query collection.
         */
				#[wasm_bindgen(js_namespace = "index")]
        pub async fn tables(opt_tag_name: Option<String>) -> JsValue;

        /**
         * Returns all aspiring (referenced but not yet created) pages as a query collection.
         */
				#[wasm_bindgen(js_namespace = "index")]
        pub async fn aspiringPages() -> JsValue;

        /**
         * Returns all tag objects as a query collection.
         */
				#[wasm_bindgen(js_namespace = "index")]
        pub async fn tags() -> JsValue;

        /**
         * Queries objects using a Lua-based collection query
         * @param tag - The tag to filter objects by
         * @param query - Lua query parameters to filter objects
         * @param scopedVariables - Optional variables to be used in the Lua query
         */
				#[wasm_bindgen(js_namespace = "index")]
        pub async fn queryLuaObjects(
            tag: &str,
            query: JsValue,
            opt_scoped_variables: Option<JsValue>,
        ) -> Vec<JsValue>;

        /**
         * Retrieves a specific object by its reference
         * @param page - The page identifier where the object is located
         * @param tag - The tag of the object
         * @param ref_ - The reference identifier of the object
         */
				#[wasm_bindgen(js_namespace = "index")]
        pub async fn getObjectByRef(page: &str, tag: &str, ref_: &str) -> Option<JsValue>;

        /**
         * Ensures that the full index is built and up-to-date
         */
				#[wasm_bindgen(js_namespace = "index")]
        pub async fn ensureFullIndex();

				#[wasm_bindgen(js_namespace = "index")]
        pub async fn reindexSpace();

				#[wasm_bindgen(js_namespace = "index")]
        pub async fn deleteObject(page: &str, tag: &str, ref_: &str);

        /**
         * Resolves a `$name` anchor to its host. Returns `ok: true` with page +
         * hostTag + range on success, or `ok: false` with `missing`/`duplicate`
         * reason. When `page` is provided, the lookup is filtered to that page.
         */
				#[wasm_bindgen(js_namespace = "index")]
        pub async fn resolveAnchor(name: &str, opt_page: &str);
    }
}
