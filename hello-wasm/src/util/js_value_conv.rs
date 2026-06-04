use std::{collections::HashMap, convert::{TryInto}};

use wasm_bindgen::JsValue;

use tap::prelude::*;

use crate::{
    errors::{
        JsValueTryConvertFromError, JsValueTryConvertFromResult,
        JsValueTryConvertToError::{self, DuplicateIntersectMembersUnsupported},
        JsValueTryConvertToResult,
    },
    util::{
        basic_types::Either,
        ts_types::{TSIntersect, TSNullable},
    },
};

pub trait JsValueTryConvertFrom {
    fn js_value_try_convert_from(value: &JsValue) -> JsValueTryConvertFromResult<Self>
    where
        Self: Sized;
}

pub trait JsValueTryConvertTo {
    fn js_value_try_convert_to(t: Self) -> JsValueTryConvertToResult<JsValue>;
}

pub trait JsValueConvertTo {
    fn js_value_convert_to(t: Self) -> JsValue;
}

impl JsValueTryConvertFrom for JsValue {
    fn js_value_try_convert_from(value: &JsValue) -> JsValueTryConvertFromResult<Self> {
        Ok(value.clone())
    }
}

impl<T: JsValueTryConvertFrom> JsValueTryConvertFrom for std::collections::HashMap<String, T> {
    fn js_value_try_convert_from(value: &JsValue) -> JsValueTryConvertFromResult<Self>
    where
        Self: Sized,
    {
        js_sys::Reflect::own_keys(value)
            .map_err(
                |e| JsValueTryConvertFromError::ReflectKeysError { err: e },
            )?
            .into_iter()
            .map(TryInto::<String>::try_into)
            .flatten()
            .map(|k| {
                let v = try_get_jsvalue_prop::<T>(value, &k)?;
                let result: Result<_, JsValueTryConvertFromError> = Ok((k, v));

                result
            })
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .collect::<std::collections::HashMap<_, _>>()
            .pipe(Ok)
    }
}

impl JsValueTryConvertFrom for String {
    fn js_value_try_convert_from(value: &JsValue) -> JsValueTryConvertFromResult<Self> {
        value.as_string().ok_or(js_value_convert_error::<Self>())
    }
}

impl<'a> JsValueTryConvertTo for &'a str {
    fn js_value_try_convert_to(t: Self) -> JsValueTryConvertToResult<JsValue> {
        Ok(t.into())
    }
}

impl JsValueTryConvertFrom for bool {
    fn js_value_try_convert_from(value: &JsValue) -> JsValueTryConvertFromResult<Self> {
        value.as_bool().ok_or(js_value_convert_error::<Self>())
    }
}

impl JsValueTryConvertFrom for f64 {
    fn js_value_try_convert_from(value: &JsValue) -> JsValueTryConvertFromResult<Self> {
        value.as_f64().ok_or(js_value_convert_error::<Self>())
    }
}

impl JsValueTryConvertFrom for i64 {
    fn js_value_try_convert_from(value: &JsValue) -> JsValueTryConvertFromResult<Self> {
        let value_f64 = js_value_try_convert_from::<f64>(value)?;

        crate::util::num::try_convert_f64_to_i64(value_f64).ok_or(js_value_convert_error::<Self>())
    }
}

impl JsValueTryConvertFrom for u64 {
    fn js_value_try_convert_from(value: &JsValue) -> JsValueTryConvertFromResult<Self> {
        let value_i64 = js_value_try_convert_from::<i64>(value)?;

        if value_i64 < 0 {
            Err(js_value_convert_error::<Self>())
        } else {
            Ok(value_i64 as u64)
        }
    }
}

impl JsValueConvertTo for u64 {
    fn js_value_convert_to(t: Self) -> JsValue {
        t.into()
    }
}

impl JsValueTryConvertFrom for i32 {
    fn js_value_try_convert_from(value: &JsValue) -> JsValueTryConvertFromResult<Self> {
        let value_i64 = js_value_try_convert_from::<i64>(value)?;

        if value_i64 >= i32::MAX as i64 || value_i64 <= -i32::MAX as i64 {
            Err(js_value_convert_error::<Self>())
        } else {
            Ok(value_i64 as i32)
        }
    }
}

impl JsValueTryConvertFrom for u32 {
    fn js_value_try_convert_from(value: &JsValue) -> JsValueTryConvertFromResult<Self> {
        let value_u64 = js_value_try_convert_from::<u64>(value)?;

        if value_u64 > u32::MAX as u64 {
            Err(js_value_convert_error::<Self>())
        } else {
            Ok(value_u64 as u32)
        }
    }
}

impl JsValueTryConvertFrom for u8 {
    fn js_value_try_convert_from(value: &JsValue) -> JsValueTryConvertFromResult<Self>
    where
        Self: Sized,
    {
        let value_u64 = js_value_try_convert_from::<u64>(value)?;

        if value_u64 > u8::MAX as u64 {
            Err(js_value_convert_error::<Self>())
        } else {
            Ok(value_u64 as u8)
        }
    }
}

impl JsValueTryConvertTo for HashMap<String, JsValue> {
    fn js_value_try_convert_to(map: Self) -> JsValueTryConvertToResult<JsValue> {
        let obj = js_sys::Object::new();

        for (key, val) in &map {
            let success = js_sys::Reflect::set(&obj, &key.into(), &val).map_err(|err| {
                JsValueTryConvertToError::ReflectSetError {
                    prop: key.clone(),
                    err,
                }
            })?;

            if !success {
                return Err(JsValueTryConvertToError::ReflectSetFailSignal);
            }
        }

        Ok(obj.into())
    }
}

impl<T: JsValueTryConvertFrom> JsValueTryConvertFrom for Option<T> {
    fn js_value_try_convert_from(value: &JsValue) -> JsValueTryConvertFromResult<Self> {
        if value.is_undefined() {
            Ok(None)
        } else {
            let typed_value = T::js_value_try_convert_from(value)?;
            Ok(Some(typed_value))
        }
    }
}

impl<T: JsValueTryConvertTo> JsValueTryConvertTo for Option<T> {
    fn js_value_try_convert_to(opt_t: Self) -> JsValueTryConvertToResult<JsValue> {
        if let Some(t) = opt_t {
            js_value_try_convert_to::<T>(t)
        } else {
            Ok(js_sys::Undefined::UNDEFINED.into())
        }
    }
}

impl<T: JsValueConvertTo> JsValueConvertTo for Option<T> {
    fn js_value_convert_to(opt_t: Self) -> JsValue {
        if let Some(t) = opt_t {
            js_value_convert_to(t)
        } else {
            JsValue::undefined()
        }
    }
}

impl<T: JsValueConvertTo> JsValueConvertTo for TSNullable<T> {
    fn js_value_convert_to(nullable_t: Self) -> JsValue {
        match nullable_t {
            TSNullable::TSNotNull(t) => js_value_convert_to(t),
            TSNullable::TSNull => JsValue::null(),
        }
    }
}

/// implementation similar to `impl<T: TryFromJsValue> TryFromJsValue for Vec<T>` from wasm-bindgen.
/// License included in licenses/.
impl<T: JsValueTryConvertFrom> JsValueTryConvertFrom for Vec<T> {
    fn js_value_try_convert_from(value: &JsValue) -> JsValueTryConvertFromResult<Self> {
        if value.is_array() {
            // all arrays must have a length prop
            let length = try_get_jsvalue_prop::<u32>(value, "length")?;
            let mut mut_out = Vec::with_capacity(length as usize);

            for i in 0..length {
                let elem = js_sys::Reflect::get_f64(&value, i as f64).map_err(|e| {
                    JsValueTryConvertFromError::ReflectGetError {
                        prop: i.to_string(),
                        err: e,
                    }
                })?;

                mut_out.push(elem);
            }

            let out = mut_out
                .into_iter()
                .map(|v| js_value_try_convert_from::<T>(&v))
                .collect::<Result<Vec<_>, _>>()?;

            Ok(out)
        } else {
            Err(js_value_convert_error::<Self>())
        }
    }
}

impl<T: JsValueTryConvertTo> JsValueTryConvertTo for Vec<T> {
    fn js_value_try_convert_to(ts: Self) -> JsValueTryConvertToResult<JsValue> {
        let arr = js_sys::Array::new();

        if ts.len() >= u32::MAX as usize {
            return Err(JsValueTryConvertToError::ArrayLargerThanU32);
        }

        for (i, t) in ts.into_iter().enumerate() {
            arr.set(i as u32, js_value_try_convert_to::<T>(t)?);
        }

        Ok(arr.into())
    }
}

impl<L: JsValueTryConvertTo, R: JsValueTryConvertTo> JsValueTryConvertTo for Either<L, R> {
    fn js_value_try_convert_to(t: Self) -> JsValueTryConvertToResult<JsValue> {
        match t {
            Either::Left(l) => js_value_try_convert_to(l),
            Either::Right(r) => js_value_try_convert_to(r),
        }
    }
}

impl<L: JsValueTryConvertFrom, R: JsValueTryConvertFrom> JsValueTryConvertFrom
    for TSIntersect<L, R>
{
    fn js_value_try_convert_from(value: &JsValue) -> JsValueTryConvertFromResult<Self>
    where
        Self: Sized,
    {
        Ok(TSIntersect {
            left: js_value_try_convert_from(value)?,
            right: js_value_try_convert_from(value)?,
        })
    }
}

impl<L: Into<HashMap<String, JsValue>>, R: Into<HashMap<String, JsValue>>> JsValueTryConvertTo
    for TSIntersect<L, R>
{
    fn js_value_try_convert_to(t: Self) -> JsValueTryConvertToResult<JsValue> {
        let map_l = Into::<HashMap<String, JsValue>>::into(t.left);
        let map_r = Into::<HashMap<String, JsValue>>::into(t.right);
        let mut mut_out = HashMap::new();

        for (key, val) in map_l {
            if mut_out.contains_key(&key) {
                return Err(DuplicateIntersectMembersUnsupported);
            } else {
                mut_out.insert(key, val);
            }
        }

        for (key, val) in map_r {
            if mut_out.contains_key(&key) {
                return Err(DuplicateIntersectMembersUnsupported);
            } else {
                mut_out.insert(key, val);
            }
        }

        js_value_try_convert_to(mut_out)
    }
}

/// Corresponds to tuple types in typescript
impl<T: JsValueTryConvertFrom, U: JsValueTryConvertFrom> JsValueTryConvertFrom for (T, U) {
    fn js_value_try_convert_from(value: &JsValue) -> JsValueTryConvertFromResult<Self>
    where
        Self: Sized {
        let tup: Vec<JsValue> = js_value_try_convert_from(value)?;

        if tup.len() != 2 {
            Err(JsValueTryConvertFromError::TupleSizeError {act: tup.len(), exp: 2usize})
        } else {
            Ok((
                js_value_try_convert_from(&tup[0])?,
                js_value_try_convert_from(&tup[1])?,
            ))
        }
    }
}

impl<T: JsValueConvertTo, U: JsValueConvertTo> JsValueConvertTo for (T, U) {
    fn js_value_convert_to(t: Self) -> JsValue {
        vec![js_value_convert_to(t.0), js_value_convert_to(t.1)].into()
    }
}

pub fn js_value_convert_error<T>() -> JsValueTryConvertFromError {
    JsValueTryConvertFromError::TypeError {
        ty: std::any::type_name::<T>(),
    }
}

/// It is best to use TryFrom directly for custom types with custom errors, since this requires
/// converting the errors to string
#[allow(dead_code)]
pub fn js_value_try_from<T>(value: &JsValue) -> JsValueTryConvertFromResult<T>
where
    T: std::convert::TryFrom<JsValue>,
    <T as std::convert::TryFrom<JsValue>>::Error: std::fmt::Display,
{
    let value: T =
        value
            .clone()
            .try_into()
            .map_err(|e: <T as std::convert::TryFrom<JsValue>>::Error| {
                JsValueTryConvertFromError::TryFromError {
                    ty: std::any::type_name::<T>(),
                    message: format!("{e}"),
                }
            })?;

    Ok(value)
}

pub fn js_value_try_convert_from<T: JsValueTryConvertFrom>(
    value: &JsValue,
) -> JsValueTryConvertFromResult<T> {
    T::js_value_try_convert_from(value)
}

pub fn try_get_jsvalue_prop<T: JsValueTryConvertFrom>(
    jv: &JsValue,
    prop: &str,
) -> JsValueTryConvertFromResult<T> {
    let value = js_sys::Reflect::get(&jv, &prop.into()).map_err(|e| {
        JsValueTryConvertFromError::ReflectGetError {
            prop: prop.to_owned(),
            err: e,
        }
    })?;

    let typed_value = T::js_value_try_convert_from(&value)?;

    Ok(typed_value)
}

pub fn js_value_try_convert_to<T: JsValueTryConvertTo>(t: T) -> JsValueTryConvertToResult<JsValue> {
    T::js_value_try_convert_to(t)
}

pub fn js_value_convert_to<T: JsValueConvertTo>(t: T) -> JsValue {
    T::js_value_convert_to(t)
}

pub fn js_value_try_convert_to_and_keep_opt<T: JsValueTryConvertTo>(
    opt_t: Option<T>,
) -> JsValueTryConvertToResult<Option<JsValue>> {
    if let Some(t) = opt_t {
        Ok(Some(js_value_try_convert_to(t)?))
    } else {
        Ok(None)
    }
}

pub fn js_value_try_convert_to_and_keep_vec<T: JsValueTryConvertTo>(
    ts: Vec<T>,
) -> JsValueTryConvertToResult<Vec<JsValue>> {
    ts.into_iter()
        .map(js_value_try_convert_to)
        .collect::<Result<Vec<_>, _>>()
}

pub fn as_str_lower(v: impl Into<&'static str>) -> String {
    v.into().to_lowercase()
}
