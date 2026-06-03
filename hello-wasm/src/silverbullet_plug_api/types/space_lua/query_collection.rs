//! TODO: Need to port other lua expression types


use std::collections::HashMap;

use wasm_bindgen::JsValue;

use crate::{
    errors::JsValueTryConvertFromError,
    util::{basic_types::Unit, js_value_conv::{JsValueTryConvertFrom, JsValueTryConvertTo, as_str_lower, js_value_try_convert_to, try_get_jsvalue_prop}},
};

use tap::prelude::*;

#[derive(strum_macros::IntoStaticStr, strum::EnumString)]
#[strum(serialize_all = "snake_case")]
pub enum FirstLast {
    First,
    Last,
}

impl JsValueTryConvertTo for FirstLast {
    fn js_value_try_convert_to(t: Self) -> crate::errors::JsValueTryConvertToResult<JsValue> {
        let jv: JsValue = as_str_lower(t).into();

        Ok(jv)
    }
}

pub struct LuaOrderBy {
    expr: JsValue, // ts: LuaExpression
    /// descending or ascending
    desc: bool,
    opt_nulls: Option<FirstLast>,
    opt_using: Option<JsValue>, // ts: string | LuaFunctionBody
}

impl JsValueTryConvertFrom for LuaOrderBy {
    fn js_value_try_convert_from(value: &JsValue) -> crate::errors::JsValueTryConvertFromResult<Self>
    where
        Self: Sized,
    {
        Ok(LuaOrderBy {
            expr: try_get_jsvalue_prop::<JsValue>(value, "expr")?,
            desc: try_get_jsvalue_prop::<bool>(value, "desc")?,
            opt_nulls: try_get_jsvalue_prop::<Option<String>>(value, "opt_nulls")?.pipe(|opt_s| {
                if let Some(s) = opt_s {
                    let res: Result<_, JsValueTryConvertFromError> =
                        s.parse::<FirstLast>()?.pipe(Some).pipe(Ok);

                    res
                } else {
                    Ok(None)
                }
            })?,
            opt_using: try_get_jsvalue_prop::<Option<JsValue>>(value, "using")?,
        })
    }
}

impl JsValueTryConvertTo for LuaOrderBy {
    fn js_value_try_convert_to(t: Self) -> crate::errors::JsValueTryConvertToResult<JsValue> {
        let mut mut_out: HashMap<String, JsValue> = HashMap::new();

        mut_out.insert("expr".to_owned(), t.expr);
        mut_out.insert("desc".to_owned(), t.desc.into());
        mut_out.insert("nulls".to_owned(), js_value_try_convert_to(t.opt_nulls)?);
        mut_out.insert("using".to_owned(), t.opt_using.into());

        Ok(js_value_try_convert_to(mut_out)?)
    }
}

pub struct LuaGroupByEntry {
    expr: JsValue, // ts: LuaExpression
    opt_alias: Option<String>,
}

impl JsValueTryConvertFrom for LuaGroupByEntry {
    fn js_value_try_convert_from(value: &JsValue) -> crate::errors::JsValueTryConvertFromResult<Self>
    where
        Self: Sized {

        Ok(LuaGroupByEntry{
            expr: try_get_jsvalue_prop::<JsValue>(value, "expr")?,
            opt_alias: try_get_jsvalue_prop::<Option<String>>(value, "alias")?,
        })
    }
}

impl JsValueTryConvertTo for LuaGroupByEntry {
    fn js_value_try_convert_to(t: Self) -> crate::errors::JsValueTryConvertToResult<JsValue> {
        let mut mut_out: HashMap<String, JsValue> = HashMap::new();

        mut_out.insert("expr".to_owned(), t.expr);
        mut_out.insert("alias".to_owned(), t.opt_alias.into());

        Ok(js_value_try_convert_to(mut_out)?)
    }
}


pub struct LuaCollectionQuery {
    opt_object_variable: Option<String>,
    opt_where: Option<JsValue>, // ts: LuaExpression
    opt_order_by: Option<Vec<LuaOrderBy>>,
    opt_select: Option<JsValue>, // ts: LuaExpression
    /// the limit of the query
    opt_limit: Option<u64>,
    /// The offset of the query
    opt_offset: Option<u64>,
    /// Whether to return only distinct values
    opt_distinct: Option<bool>,
    opt_group_by: Option<Vec<LuaGroupByEntry>>,
    opt_having: Option<JsValue>, // ts: LuaExpression
}

impl JsValueTryConvertFrom for LuaCollectionQuery {
    fn js_value_try_convert_from(value: &JsValue) -> crate::errors::JsValueTryConvertFromResult<Self>
    where
        Self: Sized {
            Ok(LuaCollectionQuery {
                opt_object_variable: try_get_jsvalue_prop::<Option<String>>(value, "objectVariable")?,
                opt_where: try_get_jsvalue_prop::<Option<JsValue>>(value, "where")?,
                opt_order_by: try_get_jsvalue_prop::<Option<Vec<LuaOrderBy>>>(value, "orderBy")?,
                opt_select: try_get_jsvalue_prop::<Option<JsValue>>(value, "select")?,
                opt_limit: try_get_jsvalue_prop::<Option<u64>>(value, "limit")?,
                opt_offset: try_get_jsvalue_prop::<Option<u64>>(value, "offset")?,
                opt_distinct: try_get_jsvalue_prop::<Option<bool>>(value, "distinct")?,
                opt_group_by: try_get_jsvalue_prop::<Option<Vec<LuaGroupByEntry>>>(value, "groupBy")?,
                opt_having: try_get_jsvalue_prop::<Option<JsValue>>(value, "having")?,
            })
    }
}

impl JsValueTryConvertTo for LuaCollectionQuery {
    fn js_value_try_convert_to(t: Self) -> crate::errors::JsValueTryConvertToResult<JsValue> {
        let mut mut_out: HashMap<String, JsValue> = HashMap::new();

        mut_out.insert("objectVariable".to_owned(), t.opt_object_variable.into());
        mut_out.insert("where".to_owned(), t.opt_where.into());
        mut_out.insert("orderBy".to_owned(), js_value_try_convert_to(t.opt_order_by)?);
        mut_out.insert("select".to_owned(), t.opt_select.into());
        mut_out.insert("limit".to_owned(), t.opt_limit.into());
        mut_out.insert("offset".to_owned(), t.opt_offset.into());
        mut_out.insert("distinct".to_owned(), t.opt_distinct.into());
        mut_out.insert("groupBy".to_owned(), js_value_try_convert_to(t.opt_group_by)?);
        mut_out.insert("having".to_owned(), t.opt_having.into());

        Ok(js_value_try_convert_to(mut_out)?)
    }
}

pub struct ASTContext<T: JsValueTryConvertFrom> {
    opt_from: Option<u64>,
    opt_to: Option<u64>,
    payload: T,
}

impl<T: JsValueTryConvertFrom> JsValueTryConvertFrom for ASTContext<T> {
    fn js_value_try_convert_from(value: &JsValue) -> crate::errors::JsValueTryConvertFromResult<Self>
    where
        Self: Sized {

        Ok(ASTContext {
            opt_from: try_get_jsvalue_prop::<_>(value, "from")?,
            opt_to: try_get_jsvalue_prop::<_>(value, "to")?,
            payload: try_get_jsvalue_prop::<T>(value, "payload")?,
        })
    }
}


pub struct NamedASTContext<T: JsValueTryConvertFrom> {
    name: String,
    context: ASTContext<T>,
}

impl<T: JsValueTryConvertFrom> JsValueTryConvertFrom for NamedASTContext<T> {
    fn js_value_try_convert_from(value: &JsValue) -> crate::errors::JsValueTryConvertFromResult<Self>
    where
        Self: Sized {
        
        Ok(NamedASTContext {
            name: try_get_jsvalue_prop::<_>(value, "name")?,
            context: try_get_jsvalue_prop::<ASTContext<T>>(value, "ctx")?,
        })
    }
}

pub struct LuaBlock<T: JsValueTryConvertFrom, U: JsValueTryConvertFrom> {
    statements: Vec<JsValue>, // ts: LuaStatement
    has_label: bool,
    has_goto: bool,
    /// the first duplicated label is recorded here for later eval
    opt_dup_label_error: Option<NamedASTContext<T>>,
    // this block declares top-level locals and therefore needs a new env
    needs_env: bool,
    // true if this block itself (not nested ones) defines at least one label
    has_label_here: bool,
    // true if this block itself (not nested ones) may create to-be-closed values
    has_close_here: bool,
    // true if this block's subtree contains any function definition
    has_function_def: bool,
    context: ASTContext<U>,
}

impl<T: JsValueTryConvertFrom, U: JsValueTryConvertFrom> JsValueTryConvertFrom for LuaBlock<T, U> {
    fn js_value_try_convert_from(value: &JsValue) -> crate::errors::JsValueTryConvertFromResult<Self>
    where
        Self: Sized {
        Ok(LuaBlock {
            statements: try_get_jsvalue_prop::<_>(value, "statements")?,
            has_label: try_get_jsvalue_prop::<Option<bool>>(value, "hasLabel")?.unwrap_or_default(),
            has_goto: try_get_jsvalue_prop::<Option<bool>>(value, "hasGoto")?.unwrap_or_default(),
            opt_dup_label_error: try_get_jsvalue_prop::<_>(value, "dupLabelError")?,
            needs_env: try_get_jsvalue_prop::<Option<bool>>(value, "needsEnv")?.unwrap_or_default(),
            has_label_here: try_get_jsvalue_prop::<Option<bool>>(value, "hasLabelHere")?.unwrap_or_default(),
            has_close_here: try_get_jsvalue_prop::<Option<bool>>(value, "hasCloseHere")?.unwrap_or_default(),
            has_function_def: try_get_jsvalue_prop::<Option<bool>>(value, "hasFunctionDef")?.unwrap_or_default(),
            context: try_get_jsvalue_prop::<_>(value, "ctx")?,
        })
    }
}