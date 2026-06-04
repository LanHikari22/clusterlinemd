//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/datastore.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.
//!
//! Exposes a key value story with query capabilities.

use std::collections::HashMap;

use tap::prelude::*;
use wasm_bindgen::JsValue;

use crate::{
    errors::{inv, JsValueTryConvertFromResult},
    silverbullet_plug_api::types::{
        datastore::{AnyKV, KvQuery, KV},
        space_lua::query_collection::LuaCollectionQuery,
    },
    util::{
        js_value_conv::{
            js_value_try_convert_from, js_value_try_convert_to,
            js_value_try_convert_to_and_keep_opt, JsValueTryConvertFrom, JsValueTryConvertTo,
        },
        util::comp,
    },
};

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "datastore")]
        pub fn set(key: Vec<String>, value: &JsValue) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "datastore")]
        pub fn batchSet(kvs: &[JsValue]) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "datastore")]
        pub fn get(key: Vec<String>) -> js_sys::Promise<Option<JsValue>>;
        #[wasm_bindgen(js_namespace = "datastore")]
        pub fn batchGet(keys: &[JsValue]) -> js_sys::Promise<Vec<JsValue>>;
        #[wasm_bindgen(js_namespace = "datastore")]
        pub fn del(key: Vec<String>) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "datastore")]
        pub fn batchDel(keys: &[JsValue]) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "datastore")]
        pub fn query(options: JsValue) -> js_sys::Promise<Vec<JsValue>>;
        #[wasm_bindgen(js_namespace = "datastore")]
        pub fn queryLua(
            prefix: Vec<String>,
            query: JsValue,
            opt_scope_variables: Option<JsValue>,
        ) -> js_sys::Promise<Vec<JsValue>>;
        #[wasm_bindgen(js_namespace = "datastore")]
        pub fn batchDeletePrefix(prefix: Vec<String>) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "datastore")]
        pub fn queryDelete(query: JsValue, opt_variables: Option<JsValue>) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "datastore")]
        pub fn listFunctions() -> js_sys::Promise<Vec<String>>;
    }
}

/**
 * Sets a value in the key value store.
 * @param key Key may be multiple. Space Lua query is able to retrieve the value from any element given.
 * @param value the value to set
 */
pub async fn set<T: JsValueTryConvertTo>(key: Vec<String>, value: T) {
    imported::set(key, &inv(js_value_try_convert_to(value)))
        .await
        .unwrap()
}

/**
 * Sets multiple values in the key value store.
 * @param kvs the key value pairs to set
 */
pub async fn batch_set<T: JsValueTryConvertTo>(kvs: Vec<KV<T>>) {
    let raw_kvs = kvs
        .into_iter()
        .map(|KV { key, value }| {
            let kv = KV {
                key: key.clone(),
                value: value,
            };

            inv(js_value_try_convert_to(kv))
        })
        .collect::<Vec<_>>();

    imported::batchSet(&raw_kvs).await.unwrap()
}

/// Gets a value from the key value store.
///
/// @param key Key may be multiple. Space Lua query is able to retrieve the value from any element given.
///
/// @returns On successful conversion, the value associated with the key (or None if not found)
pub async fn get<T: JsValueTryConvertFrom>(
    key: Vec<String>,
) -> JsValueTryConvertFromResult<Option<T>> {
    // js_value_try_convert_to is not longer under invariant conditions, as the user supplied value T
    // may not match the schema expected from javascript.

    let opt_value = imported::get(key).await.unwrap();

    if let Some(jv) = opt_value {
        Ok(Some(js_value_try_convert_from(&jv)?))
    } else {
        Ok(None)
    }
}

/**
 * Gets multiple values from the key value store.
 * @param keys the keys to get, each key has multiple subkeys to index the value by
 * @returns On successful conversion, the values associated with the keys (or None if not found)
 */
pub async fn batch_get<T: JsValueTryConvertFrom>(
    keys: Vec<Vec<String>>,
) -> JsValueTryConvertFromResult<Vec<Option<T>>> {
    let raw_keys = keys
        .into_iter()
        .map(|multk| multk.into())
        .collect::<Vec<_>>();

    imported::batchGet(&raw_keys)
        .await
        .unwrap()
        .into_iter()
        .map(|value| {
            let opt_jv = inv(js_value_try_convert_from(&value));
            match opt_jv {
                Some(jv) => js_value_try_convert_from(&jv),
                None => Ok(None),
            }
        })
        .collect::<Result<Vec<_>, _>>()
}

/**
 * Deletes a value from the key value store.
 */
pub async fn del(key: Vec<String>) {
    imported::del(key).await.unwrap()
}

/**
 * Deletes multiple values from the key value store.
 * @param keys the keys to delete, each key has multiple subkeys to index the value by
 */
pub async fn batch_del(keys: Vec<Vec<String>>) {
    let raw_keys = keys
        .into_iter()
        .map(|multk| multk.into())
        .collect::<Vec<_>>();

    imported::batchDel(&raw_keys).await.unwrap()
}

pub async fn query(opt_key: Option<Vec<String>>) -> Vec<AnyKV> {
    let options = KvQuery { prefix: opt_key }.pipe(comp(inv, js_value_try_convert_to));

    imported::query(options)
        .await
        .unwrap()
        .into_iter()
        .map(|jv| inv(js_value_try_convert_from::<AnyKV>(&jv)))
        .collect::<Vec<_>>()
}

pub async fn query_lua(
    prefix: Vec<String>,
    query: LuaCollectionQuery,
    opt_scope_variables: Option<HashMap<String, JsValue>>,
) -> Vec<JsValue> {
    imported::queryLua(
        prefix,
        inv(js_value_try_convert_to(query)),
        inv(js_value_try_convert_to_and_keep_opt(opt_scope_variables)),
    )
    .await
    .unwrap()
}

pub async fn batch_delete_prefix(prefix: Vec<String>) {
    imported::batchDeletePrefix(prefix).await.unwrap()
}

pub async fn query_delete(opt_key: Option<Vec<String>>, opt_variables: Option<JsValue>) {
    let options = KvQuery { prefix: opt_key }.pipe(comp(inv, js_value_try_convert_to));

    imported::queryDelete(options, opt_variables).await.unwrap()
}

pub async fn list_functions() -> Vec<String> {
    imported::listFunctions().await.unwrap()
}
