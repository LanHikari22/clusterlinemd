//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/space.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        /**
         * Lists all pages (files ending in .md) in the space.
         * @param unfiltered
         * @returns a list of all pages in the space represented as PageMeta objects
         */
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn listPages() -> Vec<JsValue>;
        /**
         * Get metadata for a page in the space.
         * @param name the name of the page to get metadata for
         * @returns the metadata for the page
         */
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn getPageMeta(name: &str) -> JsValue;
        /**
         * Check if a page exists in the space.
         * @param name the name of the page to check
         * @returns true if the page exists, false otherwise
         */
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn pageExists(name: &str) -> bool;
        /**
         * Read a page from the space as text.
         * @param name the name of the page to read
         * @returns the text of the page
         */
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn readPage(name: &str) -> String;
        /**
         * Read a page from the space returning both its text and meta data
         * @param name the name of the page to read
         * @returns
         *  - text: page text as a string
         *  - meta: pageMeta
         */
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn readPageWithMeta(name: &str) -> JsValue;
        /**
         * Write a page to the space.
         * @param name the name of the page to write
         * @param text the text of the page to write
         */
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn writePage(name: &str, text: &str) -> JsValue;
        /**
         * Delete a page from the space.
         * @param name the name of the page to delete
         */
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn deletePage(name: &str);
        /**
         * List all plugs in the space.
         */
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn listPlugs() -> Vec<JsValue>;
        /**
         * Lists all documents in the space (all files not ending in .md).
         */
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn listDocuments() -> Vec<JsValue>;
        /**
         * Get metadata for an document in the space.
         * @param name the path of the document to get metadata for
         */
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn getDocumentMeta(name: &str) -> JsValue;
        /**
         * Read an document from the space
         * @param name path of the document to read
         * @returns the document data as a UInt8Array
         */
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn readDocument(name: &str) -> Vec<u8>;
        /**
         * Writes a document to the space
         * @param name path of the document to write
         * @param data data itself
         */
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn writeDocument(name: &str, data: &[u8]) -> JsValue;
        /**
         * Deletes a document from the space
         * @param name path of the document to delete
         */
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn deleteDocument(name: &str);

        // Lower level-file operations

        /**
         * List all files in the space (pages, documents and plugs).
         */
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn listFiles() -> Vec<JsValue>;
        /**
         * Read a file from the space as a Uint8Array.
         * @param name the name of the file to read
         */
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn readFile(name: &str) -> Vec<u8>;
        /**
         * Reads a reference (e.g. page#header or page@20) and returns it as a string
         */
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn readRef(ref_: JsValue) -> String;
        /**
         * Read a file from the space returning both its data and meta data
         * @param name the name of the page to read
         * @returns
         *  - data: file content
         *  - meta: pageMeta
         */
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn readFileWithMeta(name: &str) -> JsValue;
        /**
         * Get metadata for a file in the space.
         * @param name the name of the file to get metadata for
         */
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn getFileMeta(name: &str) -> JsValue;
        /**
         * Write a file to the space.
         * @param name the name of the file to write
         * @param data the data of the file to write
         */
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn writeFile(name: &str, data: &[u8]) -> JsValue;
        /**
         * Delete a file from the space.
         * @param name the name of the file to delete
         */
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn deleteFile(name: &str);
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn fileExists(name: &str) -> bool;
    }
}
