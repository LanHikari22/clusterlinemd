use std::convert::TryInto;

use wasm_bindgen::JsValue;

use crate::errors::{JsValueConvertError, JsValueConvertResult};

pub trait JsValueConvert {
    fn js_value_convert(value: &JsValue) -> JsValueConvertResult<Self>
    where
        Self: Sized;
}

impl JsValueConvert for JsValue {
    fn js_value_convert(value: &JsValue) -> JsValueConvertResult<Self> {
        Ok(value.clone())
    }
}

impl<T: JsValueConvert> JsValueConvert for Option<T> {
    fn js_value_convert(value: &JsValue) -> JsValueConvertResult<Self> {
        if value.is_null_or_undefined() {
            Ok(None)
        } else {
            let typed_value = T::js_value_convert(value)?;

            Ok(Some(typed_value))
        }
    }
}

/// implementation similar to `impl<T: TryFromJsValue> TryFromJsValue for Vec<T>` from wasm-bindgen.
/// License included in licenses/.
impl<T: JsValueConvert> JsValueConvert for Vec<T> {
    fn js_value_convert(value: &JsValue) -> JsValueConvertResult<Self> {
        if value.is_array() {
            // all arrays must have a length prop
            let length = get_jsvalue_prop::<u32>(value, "length")?;
            let mut mut_out = Vec::with_capacity(length as usize);

            for i in 0..length {
                let elem = js_sys::Reflect::get_f64(&value, i as f64).map_err(|e| {
                    JsValueConvertError::JsValueConvertReflectGetError {
                        prop: i.to_string(),
                        err: e,
                    }
                })?;

                mut_out.push(elem);
            }

            let out = mut_out
                .into_iter()
                .map(|v| js_value_convert::<T>(&v))
                .collect::<Result<Vec<_>, _>>()?;

            Ok(out)
        } else {
            Err(js_value_convert_error::<Self>())
        }
    }
}

impl JsValueConvert for String {
    fn js_value_convert(value: &JsValue) -> JsValueConvertResult<Self> {
        value.as_string().ok_or(js_value_convert_error::<Self>())
    }
}

impl JsValueConvert for bool {
    fn js_value_convert(value: &JsValue) -> JsValueConvertResult<Self> {
        value.as_bool().ok_or(js_value_convert_error::<Self>())
    }
}

impl JsValueConvert for f64 {
    fn js_value_convert(value: &JsValue) -> JsValueConvertResult<Self> {
        value.as_f64().ok_or(js_value_convert_error::<Self>())
    }
}

impl JsValueConvert for i64 {
    fn js_value_convert(value: &JsValue) -> JsValueConvertResult<Self> {
        let value_f64 = js_value_convert::<f64>(value)?;

        crate::util::num::try_convert_f64_to_i64(value_f64)
            .ok_or(js_value_convert_error::<Self>())
    }
}

impl JsValueConvert for u64 {
    fn js_value_convert(value: &JsValue) -> JsValueConvertResult<Self> {
        let value_i64 = js_value_convert::<i64>(value)?;

        if value_i64 < 0 {
            Err(js_value_convert_error::<Self>())
        } else {
            Ok(value_i64 as u64)
        }
    }
}

impl JsValueConvert for i32 {
    fn js_value_convert(value: &JsValue) -> JsValueConvertResult<Self> {
        let value_i64 = js_value_convert::<i64>(value)?;

        if value_i64 >= i32::MAX as i64 || value_i64 <= -i32::MAX as i64 {
            Err(js_value_convert_error::<Self>())
        } else {
            Ok(value_i64 as i32)
        }
    }
}

impl JsValueConvert for u32 {
    fn js_value_convert(value: &JsValue) -> JsValueConvertResult<Self> {
        let value_u64 = js_value_convert::<u64>(value)?;

        if value_u64 > u32::MAX as u64 {
            Err(js_value_convert_error::<Self>())
        } else {
            Ok(value_u64 as u32)
        }
    }
}

pub fn js_value_convert_error<T>() -> JsValueConvertError {
    JsValueConvertError::JsValueConvertTypeError {
        ty: std::any::type_name::<T>(),
    }
}

/// It is best to use TryFrom directly for custom types with custom errors, since this requires
/// converting the errors to string
pub fn js_value_try_from<T>(value: &JsValue) -> JsValueConvertResult<T>
where
    T: std::convert::TryFrom<JsValue>,
    <T as std::convert::TryFrom<JsValue>>::Error: std::fmt::Display,
{
    let value: T =
        value
            .clone()
            .try_into()
            .map_err(|e: <T as std::convert::TryFrom<JsValue>>::Error| {
                JsValueConvertError::JsValueConvertTryFromError {
                    ty: std::any::type_name::<T>(),
                    message: format!("{e}"),
                }
            })?;

    Ok(value)
}

pub fn js_value_convert<T: JsValueConvert>(value: &JsValue) -> JsValueConvertResult<T> {
    T::js_value_convert(value)
}

pub fn get_jsvalue_prop<T: JsValueConvert>(jv: &JsValue, prop: &str) -> JsValueConvertResult<T> {
    let value = js_sys::Reflect::get(&jv, &prop.into()).map_err(|e| {
        JsValueConvertError::JsValueConvertReflectGetError {
            prop: prop.to_owned(),
            err: e,
        }
    })?;

    let typed_value = T::js_value_convert(&value)?;

    Ok(typed_value)
}
