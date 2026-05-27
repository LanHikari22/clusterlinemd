// These are referencing to node_modules/@silverbulletmd/silverbullet/plug-api/syscalls/editor.ts
/// Documentation from the method is taken from there, and 
/// the license is included under licenses/silverbulletmd/silverbullet.

/**
 * Returns the name of the page or document currently open in the editor.
 * @returns the current page name
 */
// export function getCurrentPage(): Promise<string> {
//   return syscall("editor.getCurrentPage");
// }

use wasm_bindgen::prelude::*;

use crate::{errors::{JsValueConvertError, PageMetaConvertError, SilverBulletSysCallsInternalResult}, silverbullet_syscalls::util};


mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    #[wasm_bindgen(js_namespace = "editor")]
    extern "C" {
        pub async fn getCurrentPage() -> String;
        pub async fn flashNotification(message: &str, typ: JsValue);
        pub async fn getCurrentPageMeta() -> Option<JsValue>;

        // pub type Plugin;

        // #[wasm_bindgen(structural, method)]
        // pub fn addCommand(this: &Plugin, command: JsValue);

        // pub type Notice;

        // #[wasm_bindgen(constructor)]
        // pub fn new(message: &str) -> Notice;
    }

}

// #[wasm_bindgen(module = "exported")]
// extern "C" {
//     pub fn my_print(s: &str) -> JsValue;
// }

#[derive(strum_macros::IntoStaticStr)]
pub enum NotificationType {
    Info, Error, Warning,
}

pub enum ReadWritestatus {
    Ro, Rw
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
        let opt_prefix = util::get_jsvalue_prop::<Option<String>>(&jv, "prefix")?;
        let css_classes = util::get_jsvalue_prop::<Vec<String>>(&jv, "cssClasses")?;
        let opt_hide = util::get_jsvalue_prop::<Option<bool>>(&jv, "hide")?;
        let opt_render_widgets = util::get_jsvalue_prop::<Option<bool>>(&jv, "renderWidgets")?;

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
        let name = util::get_jsvalue_string_prop(&jv, "name")?;
        let created = util::get_jsvalue_string_prop(&jv, "created")?;
        let last_modified = util::get_jsvalue_string_prop(&jv, "lastModified")?;
        let size = util::get_jsvalue_u64_prop_by_f64_conv(&jv, "size")?;

        let perm = {
            let perm = util::get_jsvalue_string_prop(&jv, "perm")?;

            if perm == "ro" {
                Ok(ReadWritestatus::Ro)
            } else if perm == "rw" {
                Ok(ReadWritestatus::Rw)
            } else {
                Err(PageMetaConvertError::PageMetaConvertInvalidReadWriteStatus { value: perm })
            }
        }?;

        let opt_last_opened = util::get_jsvalue_opt_u64_prop_by_f64_conv(&jv, "lastOpened")?;

        todo!()
    }
}

/// Returns the name of the page or document currently open in the editor.
/// @returns the current page name
pub async fn get_current_page() -> String {
    imported::getCurrentPage().await
}

/// Returns the meta data of the page or document currently open in the editor.
/// @returns the current page meta data
pub async fn get_current_page_meta() -> SilverBulletSysCallsInternalResult<Option<PageMeta>> {
    let opt_jv = imported::getCurrentPageMeta().await;
    if let Some(jv) = opt_jv {
        let page_meta = jv.into();

        todo!()
    } else {
        Ok(None)
    }
}


pub async fn flash_notification(message: &str, typ: NotificationType) {
    let type_name: &'static str = typ.into();

    imported::flashNotification(message, JsValue::from_str(type_name)).await
}
