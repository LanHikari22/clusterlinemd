//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/space.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.
//!
//! Exposes the space with its pages, documents and plugs.

use std::convert::{TryFrom, TryInto};

use tap::prelude::*;

use crate::{errors::inv, silverbullet_plug_api::types::index::{DocumentMeta, FileDataAndMeta, FileMeta, PageMeta, PageTextAndMeta, Ref}, util::{basic_types::Either, js_value_conv::js_value_try_convert_to}};

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn listPages() -> Vec<JsValue>;
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn getPageMeta(name: &str) -> JsValue;
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn pageExists(name: &str) -> bool;
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn readPage(name: &str) -> String;
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn readPageWithMeta(name: &str) -> JsValue;
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn writePage(name: &str, text: &str) -> JsValue;
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn deletePage(name: &str);
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn listPlugs() -> Vec<JsValue>;
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn listDocuments() -> Vec<JsValue>;
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn getDocumentMeta(name: &str) -> JsValue;
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn readDocument(name: &str) -> Vec<u8>;
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn writeDocument(name: &str, data: &[u8]) -> JsValue;
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn deleteDocument(name: &str);

        // Lower level-file operations

        #[wasm_bindgen(js_namespace = "space")]
        pub async fn listFiles() -> Vec<JsValue>;
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn readFile(name: &str) -> Vec<u8>;
        #[wasm_bindgen(js_namespace = "space")]
        pub async fn readRef(ref_: JsValue) -> String;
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

/**
 * Lists all pages (files ending in .md) in the space.
 * @returns a list of all pages in the space represented as PageMeta objects
 */
pub async fn list_pages() -> Vec<PageMeta> {
    imported::listPages()
        .await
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
        .pipe(|jv| inv(PageMeta::try_from(&jv)))
}

/**
 * Check if a page exists in the space.
 * @returns true if the page exists, false otherwise
 */
pub async fn page_exists(page_name: &str) -> bool {
    imported::pageExists(page_name).await
}

/**
 * Read a page from the space as text.
 * @returns the text of the page
 */
pub async fn read_page(page_name: &str) -> String {
    imported::readPage(page_name).await
}

/// Read a page from the space returning both its text and meta data
pub async fn read_page_with_meta(page_name: &str) -> PageTextAndMeta {
    imported::readPageWithMeta(page_name).await
        .pipe(|jv| inv(TryInto::<_>::try_into(&jv)))
}

/// Write a page to the space.
pub async fn write_page(page_name: &str, text: &str) -> PageMeta {
    imported::writePage(page_name, text).await
        .pipe(|jv| inv(TryInto::<_>::try_into(&jv)))
}

/// Delete a page from the space.
pub async fn delete_page(page_name: &str) {
    imported::deletePage(page_name).await
}

/// List all plugs in the space.
pub async fn list_plugs() -> Vec<FileMeta> {
    imported::listPlugs().await
        .into_iter()
        .map(|jv| inv(TryInto::<_>::try_into(&jv)))
        .collect::<Vec<_>>()
}

/// Lists all documents in the space (all files not ending in .md).
pub async fn list_documents() -> Vec<DocumentMeta> {
    imported::listDocuments().await
        .into_iter()
        .map(|jv| inv(TryInto::<_>::try_into(&jv)))
        .collect::<Vec<_>>()
}

/// Get metadata for an document in the space.
pub async fn get_document_meta(document_path: &str) -> DocumentMeta {
    imported::getDocumentMeta(document_path).await
        .pipe(|jv| inv(TryInto::<_>::try_into(&jv)))
}

/// Read an document from the space
pub async fn read_document(document_name: &str) -> Vec<u8> {
    imported::readDocument(document_name).await
}

/// Writes a document to the space
pub async fn write_document(document_path: &str, data: &[u8]) -> DocumentMeta {
    imported::writeDocument(document_path, data).await
        .pipe(|jv| inv(TryInto::<_>::try_into(&jv)))
}

/// Deletes a document from the space
pub async fn delete_document(document_path: &str) {
    imported::deleteDocument(document_path).await
}

// Lower level-file operations

/**
 * List all files in the space (pages, documents and plugs).
 */
pub async fn list_files() -> Vec<PageMeta> {
    imported::listFiles().await
        .into_iter()
        .map(|jv| inv(TryInto::<_>::try_into(&jv)))
        .collect::<Vec<_>>()

}

pub async fn read_file(filename: &str) -> Vec<u8> {
    imported::readFile(filename).await
}

/// Reads a reference (e.g. page#header or page@20) and returns it as a string
pub async fn read_ref(ref_: Either<&str, Ref>) -> String {
    let raw_ref = ref_
        .pipe(|jv| inv(js_value_try_convert_to(jv)));

    imported::readRef(raw_ref).await
}

/// Read a file from the space returning both its data and meta data
pub async fn read_file_with_meta(page_name: &str) -> FileDataAndMeta {
    imported::readFileWithMeta(page_name).await
        .pipe(|jv| inv(TryInto::<_>::try_into(&jv)))
}

/// Get metadata for a file in the space.
pub async fn get_file_meta(filename: &str) -> FileMeta {
    imported::getFileMeta(filename).await
        .pipe(|jv| inv(TryInto::<_>::try_into(&jv)))
}

/// Write a file to the space.
pub async fn write_file(filename: &str, data: &[u8]) -> FileMeta {
    imported::writeFile(filename, data).await
        .pipe(|jv| inv(TryInto::<_>::try_into(&jv)))
}


/// Delete a file from the space.
pub async fn delete_file(filename: &str) {
    imported::deleteFile(filename).await
}

pub async fn file_exists(name: &str) -> bool {
    imported::fileExists(name).await
}