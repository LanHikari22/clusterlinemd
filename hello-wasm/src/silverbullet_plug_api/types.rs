// types

// #[wasm_bindgen(module = "exported")]
// extern "C" {
//     pub fn my_print(s: &str) -> JsValue;
// }

use std::convert::TryInto;

use wasm_bindgen::JsValue;

use crate::{errors::{JsValueConvertError, PageMetaConvertError, SBPlugApiInternalError}, util::jsvalue_conv};

pub fn internal_value_convert_error<T>() -> SBPlugApiInternalError {
    SBPlugApiInternalError::SBPlugApiCallsInternalTypeConvertError {
        ty: std::any::type_name::<T>(),
    }
}

#[derive(strum_macros::IntoStaticStr)]
pub enum NotificationType {
    Info,
    Error,
    Warning,
}

pub enum ReadWritestatus {
    Ro,
    Rw,
}

pub struct PageDecoration {
    pub opt_prefix: Option<String>,
    pub css_classes: Vec<String>,
    pub opt_hide: Option<bool>,
    pub opt_render_widgets: Option<bool>, // defaults to true
}

impl std::convert::TryFrom<JsValue> for PageDecoration {
    type Error = JsValueConvertError;

    fn try_from(jv: JsValue) -> Result<Self, Self::Error> {
        let opt_prefix = jsvalue_conv::get_jsvalue_prop::<Option<String>>(&jv, "prefix")?;
        let css_classes = jsvalue_conv::get_jsvalue_prop::<Vec<String>>(&jv, "cssClasses")?;
        let opt_hide = jsvalue_conv::get_jsvalue_prop::<Option<bool>>(&jv, "hide")?;
        let opt_render_widgets =
            jsvalue_conv::get_jsvalue_prop::<Option<bool>>(&jv, "renderWidgets")?;

        Ok(PageDecoration {
            opt_prefix,
            css_classes,
            opt_hide,
            opt_render_widgets,
        })
    }
}

pub struct PageMeta {
    pub name: String,
    pub created: String,
    pub last_modified: String,
    pub size: u64,
    perm: ReadWritestatus,
    opt_last_opened: Option<u64>,
    opt_page_decoration: Option<PageDecoration>,
}

impl std::convert::TryFrom<JsValue> for PageMeta {
    type Error = PageMetaConvertError;

    fn try_from(jv: JsValue) -> Result<Self, Self::Error> {
        let name = jsvalue_conv::get_jsvalue_prop::<String>(&jv, "name")?;
        let created = jsvalue_conv::get_jsvalue_prop::<String>(&jv, "created")?;
        let last_modified = jsvalue_conv::get_jsvalue_prop::<String>(&jv, "lastModified")?;
        let size = jsvalue_conv::get_jsvalue_prop::<u64>(&jv, "size")?;

        let perm = {
            let perm = jsvalue_conv::get_jsvalue_prop::<String>(&jv, "perm")?;

            if perm == "ro" {
                Ok(ReadWritestatus::Ro)
            } else if perm == "rw" {
                Ok(ReadWritestatus::Rw)
            } else {
                Err(PageMetaConvertError::PageMetaConvertInvalidReadWriteStatus { value: perm })
            }
        }?;

        let opt_last_opened = jsvalue_conv::get_jsvalue_prop::<Option<u64>>(&jv, "lastOpened")?;

        let opt_page_decoration_object =
            jsvalue_conv::get_jsvalue_prop::<Option<JsValue>>(&jv, "pageDecoration")?;
        let opt_page_decoration: Option<PageDecoration> = {
            if let Some(page_decoration_object) = opt_page_decoration_object {
                let page_decoration: PageDecoration = page_decoration_object.try_into()?;

                Some(page_decoration)
            } else {
                None
            }
        };

        Ok(PageMeta {
            name,
            created,
            last_modified,
            size,
            perm,
            opt_last_opened,
            opt_page_decoration,
        })
    }
}

/// Corresponds to `Path` in @silverbulletmd/silverbullet/plug-api/lib/ref.ts
///
/// Possible values are "" or "{nonempty string}.{nonempty string}".
pub struct SBPath {
    pub data: String,
    _private: (), // prevent others from direct construction
}

impl SBPath {
    pub fn create(s: &str) -> Option<SBPath> {
        if s == "" {
            Some(SBPath {
                data: "".to_owned(),
                _private: (),
            })
        } else {
            if s.len() > 3 && s[0..s.len() - 1].contains(".") {
                Some(SBPath {
                    data: s.to_owned(),
                    _private: (),
                })
            } else {
                None
            }
        }
    }
}

pub struct Selection {
    /// number of UTF-8 units to start from
    from: u64,
    /// number of UTF-8 units to end at
    to: u64,
    text: String,
}

impl std::convert::TryFrom<JsValue> for Selection {
    type Error = JsValueConvertError;

    fn try_from(jv: JsValue) -> Result<Self, Self::Error> {
        let from = jsvalue_conv::get_jsvalue_prop::<u64>(&jv, "from")?;
        let to = jsvalue_conv::get_jsvalue_prop::<u64>(&jv, "to")?;
        let text = jsvalue_conv::get_jsvalue_prop::<String>(&jv, "text")?;

        Ok(Selection { from, to, text })
    }
}