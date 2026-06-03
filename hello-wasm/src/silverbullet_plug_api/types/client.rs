use std::collections::HashMap;

use wasm_bindgen::JsValue;

use crate::util::js_value_conv::{JsValueTryConvertFrom, JsValueTryConvertTo, try_get_jsvalue_prop, js_value_try_convert_to};

pub struct UploadFile {
    name: String,
    content_type: String,
    content: Vec<u8>,
}

impl JsValueTryConvertFrom for UploadFile {
    fn js_value_try_convert_from(value: &wasm_bindgen::prelude::JsValue) -> crate::errors::JsValueTryConvertFromResult<Self>
    where
        Self: Sized {
        Ok(UploadFile {
            name: try_get_jsvalue_prop::<_>(value, "name")?,
            content_type: try_get_jsvalue_prop::<_>(value, "contentType")?,
            content: try_get_jsvalue_prop::<_>(value, "content")?,
        })
    }
}

pub struct FilterOption {
    name: String,
    opt_description: Option<String>,
    opt_order_id: Option<u64>,
    opt_hint: Option<String>,
    opt_hint_inactive: Option<bool>,
    opt_classes: Option<String>,
    opt_prefix: Option<String>,
}
impl JsValueTryConvertTo for FilterOption {
    fn js_value_try_convert_to(t: Self) -> crate::errors::JsValueTryConvertToResult<wasm_bindgen::prelude::JsValue> {
        let mut mut_out: HashMap<String, JsValue> = HashMap::new();

        mut_out.insert("name".to_owned(), t.name.into());
        mut_out.insert("description".to_owned(), t.opt_description.into());
        mut_out.insert("orderId".to_owned(), t.opt_order_id.into());
        mut_out.insert("hint".to_owned(), t.opt_hint.into());
        mut_out.insert("hintInactive".to_owned(), t.opt_hint_inactive.into());
        mut_out.insert("classes".to_owned(), t.opt_classes.into());
        mut_out.insert("prefix".to_owned(), t.opt_prefix.into());

        Ok(js_value_try_convert_to(mut_out)?)
    }
}