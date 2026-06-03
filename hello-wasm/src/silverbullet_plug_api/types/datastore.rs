use std::collections::HashMap;

use wasm_bindgen::JsValue;

use crate::util::js_value_conv::{JsValueTryConvertFrom, JsValueTryConvertTo, try_get_jsvalue_prop, js_value_try_convert_to};

pub struct KV<T: JsValueTryConvertTo> {
    pub key: Vec<String>,
    pub value: T,
}

impl<T: JsValueTryConvertTo> JsValueTryConvertTo for KV<T> {
    fn js_value_try_convert_to(t: Self) -> crate::errors::JsValueTryConvertToResult<JsValue> {
        let mut mut_out: HashMap<String, JsValue> = HashMap::new();

        mut_out.insert("key".to_owned(), t.key.into());
        mut_out.insert("value".to_owned(), js_value_try_convert_to(t.value)?);

        Ok(js_value_try_convert_to(mut_out)?)
    }
}

pub struct AnyKV {
    pub key: Vec<String>,
    pub value: JsValue,
}

impl JsValueTryConvertFrom for AnyKV {
    fn js_value_try_convert_from(value: &JsValue) -> crate::errors::JsValueTryConvertFromResult<Self>
    where
        Self: Sized {

        Ok(AnyKV {
            key: try_get_jsvalue_prop::<Vec<String>>(value, "key")?,
            value: try_get_jsvalue_prop::<JsValue>(value, "value")?,
        })
    }
}

pub struct KvQuery {
    pub prefix: Option<Vec<String>>,
}

impl JsValueTryConvertTo for KvQuery {
    fn js_value_try_convert_to(t: Self) -> crate::errors::JsValueTryConvertToResult<JsValue> {
        let mut mut_out: HashMap<String, JsValue> = HashMap::new();

        mut_out.insert("prefix".to_owned(), t.prefix.into());

        Ok(js_value_try_convert_to(mut_out)?)
    }
}

pub struct MQStats {
    queued: u64,
    processing: u64,
    dlq: u64,
}

impl JsValueTryConvertFrom for MQStats {
    fn js_value_try_convert_from(value: &JsValue) -> crate::errors::JsValueTryConvertFromResult<Self>
    where
        Self: Sized {
            Ok(MQStats {
                queued: try_get_jsvalue_prop::<_>(value, "queued")?,
                processing: try_get_jsvalue_prop::<_>(value, "processing")?,
                dlq: try_get_jsvalue_prop::<_>(value, "dlq")?,
            })
    }
}