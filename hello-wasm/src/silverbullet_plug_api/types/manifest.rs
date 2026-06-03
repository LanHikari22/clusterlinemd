use wasm_bindgen::JsValue;

use crate::{errors::JsValueTryConvertFromError, silverbullet_plug_api::types::index::ReadWriteStatus, util::js_value_conv::{JsValueTryConvertFrom, js_value_try_convert_from, try_get_jsvalue_prop}};

use tap::prelude::*;

pub enum RequireEditor {
    Any,
    Page,
    NotPage,
    Other{s: String},
}

impl JsValueTryConvertFrom for RequireEditor {
    fn js_value_try_convert_from(jv: &JsValue) -> crate::errors::JsValueTryConvertFromResult<Self>
    where
        Self: Sized,
    {

        let s = js_value_try_convert_from::<String>(jv)?;

        if s == "any" {
            Ok(RequireEditor::Any)
        } else if s == "page" {
            Ok(RequireEditor::Page)
        } else if s == "notpage" {
            Ok(RequireEditor::NotPage)
        } else {
            Ok(RequireEditor::Other { s })
        }
    }
}

pub enum StringOrMany {
    One(String),
    Many(Vec<String>),
}

impl JsValueTryConvertFrom for StringOrMany {
    fn js_value_try_convert_from(jv: &JsValue) -> crate::errors::JsValueTryConvertFromResult<Self>
    where
        Self: Sized,
    {

        let res_s = js_value_try_convert_from::<String>(jv);

        if let Ok(s) = res_s {
            Ok(StringOrMany::One(s))
        } else {
            let many = js_value_try_convert_from::<Vec<String>>(jv)?;
            Ok(StringOrMany::Many(many))
        }
    }
}


/// Skipping desktop-only fields
pub struct PartialCommandDef {
    name: String,

    opt_contexts: Option<Vec<String>>,

    /// Default 0, higher is higher priority = higher in the list
    priority: u64,

    /// Bind to keyboard shortcut
    opt_key: Option<StringOrMany>,
    opt_mac: Option<StringOrMany>,

    hide: bool,
    opt_require_mode: Option<ReadWriteStatus>,
    opt_require_editor: Option<RequireEditor>,

    /// When true, this binding is NOT registered while vim mode is active,
    /// so the key falls through to vim.
    disable_in_vim: bool,
}



impl JsValueTryConvertFrom for PartialCommandDef {
    fn js_value_try_convert_from(jv: &JsValue) -> crate::errors::JsValueTryConvertFromResult<Self>
    where
        Self: Sized,
    {

        Ok(PartialCommandDef {
            name: try_get_jsvalue_prop::<_>(jv, "name")?,
            opt_contexts: try_get_jsvalue_prop::<_>(jv, "contexts")?,
            priority: try_get_jsvalue_prop::<Option<u64>>(jv, "priority")?.unwrap_or_default(),
            opt_key: try_get_jsvalue_prop::<_>(jv, "key")?,
            opt_mac: try_get_jsvalue_prop::<_>(jv, "mac")?,
            hide: try_get_jsvalue_prop::<Option<bool>>(jv, "hide")?.unwrap_or_default(),
            opt_require_mode: {
                let opt_s = try_get_jsvalue_prop::<Option<String>>(jv, "requireMode")?;

                match opt_s {
                    Some(s) => {
                        s
                            .parse::<ReadWriteStatus>()
                            .map_err(|_| JsValueTryConvertFromError::BadStringEnum { val: s })?
                            .pipe(Some)
                    },
                    None => None,
                }
            },
            opt_require_editor: try_get_jsvalue_prop::<_>(jv, "requireEditor")?,
            disable_in_vim: try_get_jsvalue_prop::<Option<bool>>(jv, "disableInVim")?.unwrap_or_default(),
        })
    }
}