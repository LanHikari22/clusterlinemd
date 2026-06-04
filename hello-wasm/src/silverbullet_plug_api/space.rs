//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/space.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.
//!
//! Exposes the space with its pages, documents and plugs.
//!
//! Expect IO operations to panic due to node.js file IO

use std::convert::{TryFrom, TryInto};

use tap::prelude::*;

use crate::{
    errors::inv,
    silverbullet_plug_api::types::index::{
        DocumentMeta, FileDataAndMeta, FileMeta, PageMeta, PageTextAndMeta, Ref,
    },
    util::{basic_types::Either, js_value_conv::js_value_try_convert_to},
};

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "space")]
        pub fn listPages() -> js_sys::Promise<Vec<JsValue>>;
        #[wasm_bindgen(js_namespace = "space")]
        pub fn getPageMeta(name: &str) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "space")]
        pub fn pageExists(name: &str) -> js_sys::Promise<bool>;
        #[wasm_bindgen(js_namespace = "space")]
        pub fn readPage(name: &str) -> js_sys::Promise<String>;
        #[wasm_bindgen(js_namespace = "space")]
        pub fn readPageWithMeta(name: &str) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "space")]
        pub fn writePage(name: &str, text: &str) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "space")]
        pub fn deletePage(name: &str) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "space")]
        pub fn listPlugs() -> js_sys::Promise<Vec<JsValue>>;
        #[wasm_bindgen(js_namespace = "space")]
        pub fn listDocuments() -> js_sys::Promise<Vec<JsValue>>;
        #[wasm_bindgen(js_namespace = "space")]
        pub fn getDocumentMeta(name: &str) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "space")]
        pub fn readDocument(name: &str) -> js_sys::Promise<Vec<u8>>;
        #[wasm_bindgen(js_namespace = "space")]
        pub fn writeDocument(name: &str, data: &[u8]) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "space")]
        pub fn deleteDocument(name: &str) -> js_sys::Promise<()>;

        // Lower level-file operations

        #[wasm_bindgen(js_namespace = "space")]
        pub fn listFiles() -> js_sys::Promise<Vec<JsValue>>;
        #[wasm_bindgen(js_namespace = "space")]
        pub fn readFile(name: &str) -> js_sys::Promise<Vec<u8>>;
        #[wasm_bindgen(js_namespace = "space")]
        pub fn readRef(ref_: JsValue) -> js_sys::Promise<String>;
        #[wasm_bindgen(js_namespace = "space")]
        pub fn readFileWithMeta(name: &str) -> js_sys::Promise<JsValue>;

        #[wasm_bindgen(js_namespace = "space")]
        pub fn getFileMeta(name: &str) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "space")]
        pub fn writeFile(name: &str, data: &[u8]) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "space")]
        pub fn deleteFile(name: &str) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "space")]
        pub fn fileExists(name: &str) -> js_sys::Promise<bool>;
    }
}

/**
 * Lists all pages (files ending in .md) in the space.
 * @returns a list of all pages in the space represented as PageMeta objects
 */
pub async fn list_pages() -> Vec<PageMeta> {
    imported::listPages()
        .await
        .unwrap()
        .into_iter()
        .map(|jv| inv(PageMeta::try_from(&jv)))
        .collect::<Vec<_>>()
}

/**
 * Get metadata for a page in the space.
 * @returns the metadata for the page
 */
pub async fn get_page_meta(page_name: &str) -> PageMeta {
    imported::getPageMeta(page_name)
        .await
        .unwrap()
        .pipe(|jv| inv(PageMeta::try_from(&jv)))
}

/**
 * Check if a page exists in the space.
 * @returns true if the page exists, false otherwise
 */
pub async fn page_exists(page_name: &str) -> bool {
    imported::pageExists(page_name).await.unwrap()
}

/**
 * Read a page from the space as text.
 * @returns the text of the page
 */
pub async fn read_page(page_name: &str) -> String {
    imported::readPage(page_name).await.unwrap()
}

/// Read a page from the space returning both its text and meta data
pub async fn read_page_with_meta(page_name: &str) -> PageTextAndMeta {
    imported::readPageWithMeta(page_name)
        .await
        .unwrap()
        .pipe(|jv| inv(TryInto::<_>::try_into(&jv)))
}

/// Write a page to the space.
pub async fn write_page(page_name: &str, text: &str) -> PageMeta {
    imported::writePage(page_name, text)
        .await
        .unwrap()
        .pipe(|jv| inv(TryInto::<_>::try_into(&jv)))
}

/// Delete a page from the space.
pub async fn delete_page(page_name: &str) {
    imported::deletePage(page_name).await.unwrap()
}

/// List all plugs in the space.
pub async fn list_plugs() -> Vec<FileMeta> {
    imported::listPlugs()
        .await
        .unwrap()
        .into_iter()
        .map(|jv| inv(TryInto::<_>::try_into(&jv)))
        .collect::<Vec<_>>()
}

/// Lists all documents in the space (all files not ending in .md).
pub async fn list_documents() -> Vec<DocumentMeta> {
    imported::listDocuments()
        .await
        .unwrap()
        .into_iter()
        .map(|jv| inv(TryInto::<_>::try_into(&jv)))
        .collect::<Vec<_>>()
}

/// Get metadata for an document in the space.
pub async fn get_document_meta(document_path: &str) -> DocumentMeta {
    imported::getDocumentMeta(document_path)
        .await
        .unwrap()
        .pipe(|jv| inv(TryInto::<_>::try_into(&jv)))
}

/// Read an document from the space
pub async fn read_document(document_name: &str) -> Vec<u8> {
    imported::readDocument(document_name).await.unwrap()
}

/// Writes a document to the space
pub async fn write_document(document_path: &str, data: &[u8]) -> DocumentMeta {
    imported::writeDocument(document_path, data)
        .await
        .unwrap()
        .pipe(|jv| inv(TryInto::<_>::try_into(&jv)))
}

/// Deletes a document from the space
pub async fn delete_document(document_path: &str) {
    imported::deleteDocument(document_path).await.unwrap()
}

// Lower level-file operations

/**
 * List all files in the space (pages, documents and plugs).
 */
pub async fn list_files() -> Vec<PageMeta> {
    imported::listFiles()
        .await
        .unwrap()
        .into_iter()
        .map(|jv| inv(TryInto::<_>::try_into(&jv)))
        .collect::<Vec<_>>()
}

pub async fn read_file(filename: &str) -> Vec<u8> {
    imported::readFile(filename).await.unwrap()
}

/// Reads a reference (e.g. page#header or page@20) and returns it as a string
pub async fn read_ref(ref_: Either<&str, Ref>) -> String {
    let raw_ref = ref_.pipe(|jv| inv(js_value_try_convert_to(jv)));

    imported::readRef(raw_ref).await.unwrap()
}

/// Read a file from the space returning both its data and meta data
pub async fn read_file_with_meta(page_name: &str) -> FileDataAndMeta {
    imported::readFileWithMeta(page_name)
        .await
        .unwrap()
        .pipe(|jv| inv(TryInto::<_>::try_into(&jv)))
}

/// Get metadata for a file in the space.
pub async fn get_file_meta(filename: &str) -> FileMeta {
    imported::getFileMeta(filename)
        .await
        .unwrap()
        .pipe(|jv| inv(TryInto::<_>::try_into(&jv)))
}

/// Write a file to the space. The path needs to already exist.
///
/// This corresponds to node.js fs.writeFile (See [nodejs.org docs](https://nodejs.org/api/fs.html#filehandlewritefiledata-options)).
///
/// # Panics
///
/// Can panic due to exceptions from fs.writeFile.
pub async fn write_file(filename: &str, data: &[u8]) -> FileMeta {
    let jv = imported::writeFile(filename, data).await.unwrap();
    let out = inv(TryInto::<_>::try_into(&jv));

    out
}

/// Delete a file from the space.
pub async fn delete_file(filename: &str) {
    imported::deleteFile(filename).await.unwrap()
}

pub async fn file_exists(name: &str) -> bool {
    imported::fileExists(name).await.unwrap()
}
