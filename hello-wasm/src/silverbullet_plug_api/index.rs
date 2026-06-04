//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/index.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.
//!
//! Exposes the SilverBullet object indexing system

use std::collections::HashMap;

use crate::{
    errors::{inv, ResolveAnchorError},
    silverbullet_plug_api::types::{
        index::{ObjectValue, ResolveAnchorData, TaggedObject, ValidatedObject},
        space_lua::query_collection::LuaCollectionQuery,
    },
    util::{
        js_value_conv::{
            js_value_try_convert_from, js_value_try_convert_to,
            js_value_try_convert_to_and_keep_opt, JsValueTryConvertFrom, JsValueTryConvertTo,
        },
        ts_types::TSIntersect,
        util::comp,
    },
};

use tap::prelude::*;
use wasm_bindgen::JsValue;

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "index")]
        pub fn indexObjects(page: &str, objects: Vec<JsValue>) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "index")]
        pub fn validateObjects(
            page: &str,
            objects: Vec<JsValue>,
        ) -> js_sys::Promise<Option<JsValue>>;
        #[wasm_bindgen(js_namespace = "index")]
        pub fn previewProcessedObjects(
            page: &str,
            objects: Vec<JsValue>,
        ) -> js_sys::Promise<Vec<JsValue>>;
        #[wasm_bindgen(js_namespace = "index")]
        pub fn objects(tagName: &str) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "index")]
        pub fn pages(tagName: Option<String>) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "index")]
        pub fn subPages(pageName: &str) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "index")]
        pub fn documents() -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "index")]
        pub fn links() -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "index")]
        pub fn tasks(tagName: Option<String>) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "index")]
        pub fn headers(tagName: Option<String>) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "index")]
        pub fn items(tagName: Option<String>) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "index")]
        pub fn paragraphs(tagName: Option<String>) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "index")]
        pub fn tables(tagName: Option<String>) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "index")]
        pub fn aspiringPages() -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "index")]
        pub fn tags() -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "index")]
        pub fn queryLuaObjects(
            tag: &str,
            query: JsValue,
            opt_scoped_variables: Option<JsValue>,
        ) -> js_sys::Promise<Vec<JsValue>>;
        #[wasm_bindgen(js_namespace = "index")]
        pub fn getObjectByRef(
            page: &str,
            tag: &str,
            ref_: &str,
        ) -> js_sys::Promise<Option<JsValue>>;
        #[wasm_bindgen(js_namespace = "index")]
        pub fn ensureFullIndex() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "index")]
        pub fn reindexSpace() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "index")]
        pub fn deleteObject(page: &str, tag: &str, ref_: &str) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "index")]
        pub fn resolveAnchor(name: &str, opt_page: &str) -> js_sys::Promise<JsValue>;
    }
}

/**
 * Indexes objects for a specific page
 * @param page - The page identifier where objects will be indexed
 * @param objects - Array of objects to be indexed
 */
pub async fn index_objects<T: Into<HashMap<String, JsValue>>>(
    page: &str,
    objects: Vec<TSIntersect<ObjectValue, T>>,
) {
    let raw_objects = objects
        .into_iter()
        .map(comp(inv, js_value_try_convert_to))
        .collect::<Vec<_>>();

    imported::indexObjects(page, raw_objects).await.unwrap()
}

pub async fn validate_objects<T, U>(
    page: &str,
    objects: Vec<TSIntersect<ObjectValue, T>>,
) -> Option<ValidatedObject<U>>
where
    T: Into<HashMap<String, JsValue>>,
    U: JsValueTryConvertFrom,
{
    let raw_objects = objects
        .into_iter()
        .map(comp(inv, js_value_try_convert_to))
        .collect::<Vec<_>>();

    let opt_raw_res = imported::validateObjects(page, raw_objects).await.unwrap();

    match opt_raw_res {
        Some(raw_res) => inv(js_value_try_convert_from::<ValidatedObject<U>>(&raw_res)).pipe(Some),
        None => None,
    }
}

/**
 * Run the full indexing pipeline (validation, multi-tag expansion,
 * tag transforms) and return the resulting objects each paired with
 * the tag they're indexed under. Read-only — no DB writes.
 */
pub async fn preview_processed_objects<T, U>(
    page: &str,
    objects: Vec<TSIntersect<ObjectValue, T>>,
) -> Vec<TaggedObject<U>>
where
    T: Into<HashMap<String, JsValue>>,
    U: JsValueTryConvertFrom,
{
    let raw_objects = objects
        .into_iter()
        .map(comp(inv, js_value_try_convert_to))
        .collect::<Vec<_>>();

    imported::previewProcessedObjects(page, raw_objects)
        .await
        .unwrap()
        .into_iter()
        .map(|jv| inv(js_value_try_convert_from(&jv)))
        .collect::<Vec<_>>()
}

/**
 * Returns objects carrying the given tag as a query collection.
 */
pub async fn objects(tag_name: &str) -> LuaCollectionQuery {
    imported::objects(tag_name)
        .await
        .unwrap()
        .pipe(|jv| inv(js_value_try_convert_from::<LuaCollectionQuery>(&jv)))
}

/**
 * Returns all pages (optionally filtered by an additional tag) as a query collection.
 */
pub async fn pages(opt_tag_name: Option<String>) -> LuaCollectionQuery {
    imported::pages(opt_tag_name)
        .await
        .unwrap()
        .pipe(|jv| inv(js_value_try_convert_from::<LuaCollectionQuery>(&jv)))
}

/**
 * Returns all sub-pages of the given page (pages whose name starts with `<pageName>/`)
 * as a query collection.
 */
pub async fn sub_pages(page_name: &str) -> LuaCollectionQuery {
    imported::subPages(page_name)
        .await
        .unwrap()
        .pipe(|jv| inv(js_value_try_convert_from::<LuaCollectionQuery>(&jv)))
}

/**
 * Returns all documents as a query collection.
 */
pub async fn documents() -> LuaCollectionQuery {
    imported::documents()
        .await
        .unwrap()
        .pipe(|jv| inv(js_value_try_convert_from::<LuaCollectionQuery>(&jv)))
}

/**
 * Returns all links as a query collection.
 */
pub async fn links() -> LuaCollectionQuery {
    imported::links()
        .await
        .unwrap()
        .pipe(|jv| inv(js_value_try_convert_from::<LuaCollectionQuery>(&jv)))
}

/**
 * Returns all tasks (optionally filtered by an additional tag) as a query collection.
 */
pub async fn tasks(opt_tag_name: Option<String>) -> LuaCollectionQuery {
    imported::tasks(opt_tag_name)
        .await
        .unwrap()
        .pipe(|jv| inv(js_value_try_convert_from::<LuaCollectionQuery>(&jv)))
}

/**
 * Returns all headers (optionally filtered by an additional tag) as a query collection.
 */
pub async fn headers(opt_tag_name: Option<String>) -> LuaCollectionQuery {
    imported::headers(opt_tag_name)
        .await
        .unwrap()
        .pipe(|jv| inv(js_value_try_convert_from::<LuaCollectionQuery>(&jv)))
}

/**
 * Returns all list items (optionally filtered by an additional tag) as a query collection.
 */
pub async fn items(opt_tag_name: Option<String>) -> LuaCollectionQuery {
    imported::items(opt_tag_name)
        .await
        .unwrap()
        .pipe(|jv| inv(js_value_try_convert_from::<LuaCollectionQuery>(&jv)))
}

/**
 * Returns all paragraphs (optionally filtered by an additional tag) as a query collection.
 */
pub async fn paragraphs(opt_tag_name: Option<String>) -> LuaCollectionQuery {
    imported::paragraphs(opt_tag_name)
        .await
        .unwrap()
        .pipe(|jv| inv(js_value_try_convert_from::<LuaCollectionQuery>(&jv)))
}

/**
 * Returns all tables (optionally filtered by an additional tag) as a query collection.
 */
pub async fn tables(opt_tag_name: Option<String>) -> LuaCollectionQuery {
    imported::tables(opt_tag_name)
        .await
        .unwrap()
        .pipe(|jv| inv(js_value_try_convert_from::<LuaCollectionQuery>(&jv)))
}

/**
 * Returns all aspiring (referenced but not yet created) pages as a query collection.
 */
pub async fn aspiring_pages() -> LuaCollectionQuery {
    imported::aspiringPages()
        .await
        .unwrap()
        .pipe(|jv| inv(js_value_try_convert_from::<LuaCollectionQuery>(&jv)))
}

/**
 * Returns all tag objects as a query collection.
 */
pub async fn tags() -> LuaCollectionQuery {
    imported::tags()
        .await
        .unwrap()
        .pipe(|jv| inv(js_value_try_convert_from::<LuaCollectionQuery>(&jv)))
}

/**
 * Queries objects using a Lua-based collection query
 * @param tag - The tag to filter objects by
 * @param query - Lua query parameters to filter objects
 * @param opt_scoped_variables - Optional variables to be used in the Lua query
 */
pub async fn query_lua_objects<T, U>(
    tag: &str,
    query: LuaCollectionQuery,
    opt_scoped_variables: Option<T>,
) -> Vec<TSIntersect<ObjectValue, U>>
where
    T: JsValueTryConvertTo,
    U: JsValueTryConvertFrom,
{
    imported::queryLuaObjects(
        tag,
        inv(js_value_try_convert_to(query)),
        inv(js_value_try_convert_to_and_keep_opt(opt_scoped_variables)),
    )
    .await
    .unwrap()
    .into_iter()
    .map(|v| inv(js_value_try_convert_from(&v)))
    .collect::<Vec<_>>()
}

/**
 * Retrieves a specific object by its reference
 * @param page - The page identifier where the object is located
 * @param tag - The tag of the object
 * @param ref_ - The reference identifier of the object
 */
pub async fn get_object_by_ref<T>(
    page: &str,
    tag: &str,
    ref_: &str,
) -> Option<TSIntersect<ObjectValue, T>>
where
    T: JsValueTryConvertFrom,
{
    match imported::getObjectByRef(page, tag, ref_).await.unwrap() {
        Some(raw_res) => inv(js_value_try_convert_from(&raw_res)),
        None => None,
    }
}

/**
 * Ensures that the full index is built and up-to-date
 */
pub async fn ensure_full_index() {
    imported::ensureFullIndex().await.unwrap()
}

pub async fn reindex_space() {
    imported::reindexSpace().await.unwrap()
}

pub async fn delete_object(page: &str, tag: &str, ref_: &str) {
    imported::deleteObject(page, tag, ref_).await.unwrap()
}

/**
 * Resolves a `$name` anchor to its host.
 * When `page` is provided, the lookup is filtered to that page.
 */
pub async fn resolve_anchor(
    name: &str,
    opt_page: &str,
) -> Result<ResolveAnchorData, ResolveAnchorError> {
    imported::resolveAnchor(name, opt_page)
        .await
        .unwrap()
        .pipe(|jv| {
            inv(js_value_try_convert_from::<
                Result<ResolveAnchorData, ResolveAnchorError>,
            >(&jv))
        })
}
