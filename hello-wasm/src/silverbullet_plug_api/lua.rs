//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/lua.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.

use tap::prelude::*;
use wasm_bindgen::JsValue;

use crate::{
    errors::JsValueTryConvertFromResult,
    silverbullet_plug_api::types::space_lua::query_collection::LuaBlock,
    util::js_value_conv::{js_value_try_convert_from, JsValueTryConvertFrom},
};

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "lua")]
        pub fn parse(code: &str) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "lua")]
        pub fn parseExpression(expression: &str) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "lua")]
        pub fn evalExpression(expression: &str) -> js_sys::Promise<JsValue>;
    }
}

pub async fn parse<T, U>(code: &str) -> JsValueTryConvertFromResult<LuaBlock<T, U>>
where
    T: JsValueTryConvertFrom,
    U: JsValueTryConvertFrom,
{
    imported::parse(code)
        .await
        .unwrap()
        .pipe(|jv| js_value_try_convert_from(&jv))
}

pub async fn parse_expression(expression: &str) -> JsValue {
    imported::parseExpression(expression).await.unwrap()
}

pub async fn eval_expression(expression: &str) -> JsValue {
    imported::evalExpression(expression).await.unwrap()
}
