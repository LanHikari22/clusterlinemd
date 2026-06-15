// types

// #[wasm_bindgen(module = "exported")]
// extern "C" {
//     pub fn my_print(s: &str) -> JsValue;
// }

use std::{collections::HashMap, convert::{TryInto}};

use wasm_bindgen::JsValue;

use tap::prelude::*;

use crate::{
    errors::{
        JsValueTryConvertFromError, JsValueTryConvertFromResult, JsValueTryConvertToError, JsValueTryConvertToResult, PageMetaConvertError, ResolveAnchorError, SBDateTimeParseError
    },
    util::{
        basic_types::{FinU32, FinU32NzInc},
        js_value_conv::{
            self, JsValueTryConvertFrom, JsValueTryConvertTo, js_value_convert_to, js_value_try_convert_from, js_value_try_convert_to, try_get_jsvalue_prop
        },
        ts_types::TSIntersect,
    },
};

pub fn internal_value_convert_error<T>() -> JsValueTryConvertFromError {
    JsValueTryConvertFromError::TypeError {
        ty: std::any::type_name::<T>(),
    }
}

pub const INVARIANT_JS_VALUE_CONVESION_TRACKS_EXPECTED_TS_SCHEMA: &'static str = 
    "Invariant: JsValue conversion usage tracks expected data structures in JS side";

// ---

#[derive(strum_macros::IntoStaticStr)]
pub enum AssetEncoding {
    Utf8,
    Dataurl,
}

#[derive(strum::EnumString, Debug)]
#[strum(serialize_all = "snake_case")]
pub enum ReadWriteStatus {
    /// Read-only
    Ro,
    /// Read-write
    Rw,
}

#[derive(Debug)]
pub struct FileMeta {
    name: String,
    /// created through assets.getMtime, which represents it through
    /// a timestamp like from Date.now().
    created: u64,
    /// timestamp
    last_modified: u64,
    content_type: String,
    size: u64,
    perm: ReadWriteStatus,
}

impl std::convert::TryFrom<&JsValue> for FileMeta {
    type Error = JsValueTryConvertFromError;

    fn try_from(jv: &JsValue) -> Result<Self, Self::Error> {
        Ok(FileMeta {
            name: js_value_conv::try_get_jsvalue_prop::<String>(jv, "name")?,
            created: js_value_conv::try_get_jsvalue_prop::<u64>(jv, "created")?,
            last_modified: js_value_conv::try_get_jsvalue_prop::<u64>(jv, "lastModified")?,
            content_type: js_value_conv::try_get_jsvalue_prop::<String>(jv, "contentType")?,
            size: js_value_conv::try_get_jsvalue_prop::<u64>(jv, "size")?,
            perm: js_value_conv::try_get_jsvalue_prop::<String>(jv, "perm")?
                .parse::<ReadWriteStatus>()?,
        })
    }
}

pub struct FileDataAndMeta {
    data: Vec<u8>,
    meta: FileMeta,
}

impl std::convert::TryFrom<&JsValue> for FileDataAndMeta {
    type Error = JsValueTryConvertFromError;

    fn try_from(jv: &JsValue) -> Result<Self, Self::Error> {
        Ok(FileDataAndMeta {
            data: js_value_conv::try_get_jsvalue_prop::<_>(jv, "data")?,
            meta: js_value_conv::try_get_jsvalue_prop::<JsValue>(jv, "meta")?
                .pipe(|jv| TryInto::<FileMeta>::try_into(&jv))?,
        })
    }
}

pub struct CategoryDefinition {
    name: String,
    opt_description: Option<String>,
    /// categories are sorted in ascending order. This defaults to 0.
    opt_order: Option<u64>,
}

impl JsValueTryConvertFrom for CategoryDefinition {
    fn js_value_try_convert_from(
        value: &JsValue,
    ) -> crate::errors::JsValueTryConvertFromResult<Self>
    where
        Self: Sized,
    {
        Ok(CategoryDefinition {
            name: js_value_conv::try_get_jsvalue_prop::<_>(value, "name")?,
            opt_description: js_value_conv::try_get_jsvalue_prop::<_>(value, "description")?,
            opt_order: js_value_conv::try_get_jsvalue_prop::<_>(value, "order")?,
        })
    }
}

impl JsValueTryConvertTo for CategoryDefinition {
    fn js_value_try_convert_to(t: Self) -> crate::errors::JsValueTryConvertToResult<JsValue> {
        let mut mut_out: HashMap<String, JsValue> = HashMap::new();

        mut_out.insert("name".to_owned(), t.name.into());
        mut_out.insert("description".to_owned(), t.opt_description.into());
        mut_out.insert("order".to_owned(), t.opt_order.into());

        Ok(js_value_try_convert_to(mut_out)?)
    }
}

#[derive(strum_macros::IntoStaticStr)]
pub enum NotificationType {
    Info,
    Error,
    Warning,
}

#[derive(Debug)]
pub struct PageDecoration {
    pub opt_prefix: Option<String>,
    pub css_classes: Vec<String>,
    pub opt_hide: Option<bool>,
    pub opt_render_widgets: Option<bool>, // defaults to true
}

impl JsValueTryConvertFrom for PageDecoration {
    fn js_value_try_convert_from(jv: &JsValue) -> crate::errors::JsValueTryConvertFromResult<Self>
    where
        Self: Sized,
    {
        let opt_prefix = js_value_conv::try_get_jsvalue_prop::<Option<String>>(jv, "prefix")?;
        let css_classes = js_value_conv::try_get_jsvalue_prop::<Vec<String>>(jv, "cssClasses")?;
        let opt_hide = js_value_conv::try_get_jsvalue_prop::<Option<bool>>(jv, "hide")?;
        let opt_render_widgets =
            js_value_conv::try_get_jsvalue_prop::<Option<bool>>(jv, "renderWidgets")?;

        Ok(PageDecoration {
            opt_prefix,
            css_classes,
            opt_hide,
            opt_render_widgets,
        })
    }
}

/// YYYY-MM-DDThh:mm:ss.sss
#[derive(Debug)]
pub struct SBDateTime {
    pub year: u32,
    pub month: FinU32NzInc<12>,
    pub day: FinU32NzInc<31>,
    pub hour: FinU32<24>,
    pub min: FinU32<60>,
    pub sec: FinU32<60>,
    pub ms: FinU32<1000>,
}

impl std::str::FromStr for SBDateTime {
    type Err = crate::errors::SBDateTimeParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();

        if s.len() != "YYYY-MM-DDThh:mm:ss.sss".len() {
            return Err(SBDateTimeParseError::InvalidSyntax {
                reason: "invalid length",
            });
        }

        if !s.is_ascii() {
            return Err(SBDateTimeParseError::InvalidSyntax {
                reason: "must be ascii",
            });
        }

        // https://doc.rust-lang.org/stable/std/slice/trait.SliceIndex.html#associatedtype.Output-1
        // - string slice is byte access. Generally, this is incorrect, but we have the variant that
        //   we are dealing with ASCII characters, so byte and character bounds coincide.

        if &s[4..5] != "-"
            || &s[7..8] != "-"
            || &s[10..11] != "T"
            || &s[13..14] != ":"
            || &s[16..17] != ":"
            || &s[19..20] != "."
        {
            return Err(SBDateTimeParseError::InvalidSyntax {
                reason: "invalid magic",
            });
        }

        let yyyy = (&s[0..4]).parse::<u32>()?;
        let mm = (&s[5..7]).parse::<u32>()?.pipe(FinU32NzInc::<12>::create)?;

        let dd = (&s[8..10])
            .parse::<u32>()?
            .pipe(FinU32NzInc::<31>::create)?;

        let hh = (&s[11..13]).parse::<u32>()?.pipe(FinU32::<24>::create)?;
        let min = (&s[14..16]).parse::<u32>()?.pipe(FinU32::<60>::create)?;
        let ss = (&s[17..19]).parse::<u32>()?.pipe(FinU32::<60>::create)?;
        let sss = (&s[20..]).parse::<u32>()?.pipe(FinU32::<1000>::create)?;

        Ok(Self {
            year: yyyy,
            month: mm,
            day: dd,
            hour: hh,
            min,
            sec: ss,
            ms: sss,
        })
    }
}

/// YYYY-MM-DDThh:mm:ss.sss
impl std::fmt::Display for SBDateTime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}",
            self.year,
            self.month.data,
            self.day.data,
            self.hour.data,
            self.min.data,
            self.sec.data,
            self.ms.data
        )
    }
}

#[derive(Debug)]
pub struct PageMeta {
    pub name: String,
    /// This is created by localDateString in the silverbullet codebase
    pub created: SBDateTime,
    /// This is created by localDateString in the silverbullet codebase
    pub last_modified: SBDateTime,
    pub perm: ReadWriteStatus,
    pub opt_last_opened: Option<u64>,
    pub opt_page_decoration: Option<PageDecoration>,
}

impl std::convert::TryFrom<&JsValue> for PageMeta {
    type Error = PageMetaConvertError;

    fn try_from(jv: &JsValue) -> Result<Self, Self::Error> {
        let name = js_value_conv::try_get_jsvalue_prop::<String>(jv, "name")?;

        let created =
            js_value_conv::try_get_jsvalue_prop::<String>(jv, "created")?.parse::<SBDateTime>()?;
        let last_modified = js_value_conv::try_get_jsvalue_prop::<String>(jv, "lastModified")?
            .parse::<SBDateTime>()?;

        let perm = js_value_conv::try_get_jsvalue_prop::<String>(jv, "perm")?
            .parse::<ReadWriteStatus>()?;

        let opt_last_opened =
            js_value_conv::try_get_jsvalue_prop::<Option<u64>>(jv, "lastOpened")?;

        let opt_page_decoration_object =
            js_value_conv::try_get_jsvalue_prop::<Option<JsValue>>(jv, "pageDecoration")?;
        let opt_page_decoration: Option<PageDecoration> = {
            if let Some(page_decoration_object) = opt_page_decoration_object {
                let page_decoration: PageDecoration =
                    js_value_try_convert_from(&page_decoration_object)?;

                Some(page_decoration)
            } else {
                None
            }
        };

        Ok(PageMeta {
            name,
            created: created,
            last_modified: last_modified,
            perm,
            opt_last_opened,
            opt_page_decoration,
        })
    }
}

pub struct PageTextAndMeta {
    text: String,
    meta: PageMeta,
}

impl std::convert::TryFrom<&JsValue> for PageTextAndMeta {
    type Error = PageMetaConvertError;

    fn try_from(jv: &JsValue) -> Result<Self, Self::Error> {
        Ok(PageTextAndMeta {
            text: try_get_jsvalue_prop::<_>(jv, "text")?,
            meta: (&try_get_jsvalue_prop::<JsValue>(jv, "meta")?).try_into()?,
        })
    }
}

pub struct DocumentMeta {
    name: String,
    content_type: String,
    created: SBDateTime,
    last_modified: SBDateTime,
    size: u64,
    perm: ReadWriteStatus,
    extension: String,
}

impl std::convert::TryFrom<&JsValue> for DocumentMeta {
    type Error = PageMetaConvertError;

    fn try_from(jv: &JsValue) -> Result<Self, Self::Error> {
        let name = js_value_conv::try_get_jsvalue_prop::<String>(jv, "name")?;
        let content_type = js_value_conv::try_get_jsvalue_prop::<String>(jv, "contentType")?;

        let created =
            js_value_conv::try_get_jsvalue_prop::<String>(jv, "created")?.parse::<SBDateTime>()?;
        let last_modified = js_value_conv::try_get_jsvalue_prop::<String>(jv, "lastModified")?
            .parse::<SBDateTime>()?;

        let size = js_value_conv::try_get_jsvalue_prop::<u64>(jv, "size")?;

        let perm = js_value_conv::try_get_jsvalue_prop::<String>(jv, "perm")?
            .parse::<ReadWriteStatus>()?;

        let extension = js_value_conv::try_get_jsvalue_prop::<String>(jv, "extension")?;

        Ok(DocumentMeta {
            name,
            content_type,
            created,
            last_modified,
            size,
            perm,
            extension,
        })
    }
}

pub struct SyscallMeta {
    name: String,
    required_permissions: Vec<String>,
    arg_count: u64,
}

impl JsValueTryConvertFrom for SyscallMeta {
    fn js_value_try_convert_from(jv: &JsValue) -> crate::errors::JsValueTryConvertFromResult<Self>
    where
        Self: Sized,
    {

        let name = js_value_conv::try_get_jsvalue_prop::<String>(jv, "name")?;
        let required_permissions = js_value_conv::try_get_jsvalue_prop::<Vec<String>>(jv, "requiredPermissions")?;
        let arg_count = js_value_conv::try_get_jsvalue_prop::<u64>(jv, "argCount")?;

        Ok(SyscallMeta {
            name,
            required_permissions,
            arg_count,
        })
    }
}



/// Corresponds to `Path` in @silverbulletmd/silverbullet/plug-api/lib/ref.ts
///
/// Possible values are "" or "{nonempty string}.{nonempty string}".
#[derive(Debug)]
pub struct SBPath {
    pub data: String,
    _private: (), // prevent others from direct construction
}

impl SBPath {
    pub fn new(s: &str) -> Option<SBPath> {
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
    type Error = JsValueTryConvertFromError;

    fn try_from(jv: JsValue) -> Result<Self, Self::Error> {
        let from = js_value_conv::try_get_jsvalue_prop::<u64>(&jv, "from")?;
        let to = js_value_conv::try_get_jsvalue_prop::<u64>(&jv, "to")?;
        let text = js_value_conv::try_get_jsvalue_prop::<String>(&jv, "text")?;

        Ok(Selection { from, to, text })
    }
}

pub enum RefDetails {
    Position(u64),
    LineColumn(u64, u64),
    Header(String),
    Anchor(String),
}

impl JsValueTryConvertTo for RefDetails {
    fn js_value_try_convert_to(t: Self) -> crate::errors::JsValueTryConvertToResult<JsValue> {
        let mut mut_out: HashMap<String, JsValue> = HashMap::new();

        match t {
            RefDetails::Position(p) => {
                mut_out.insert("type".to_owned(), "position".into());
                mut_out.insert("pos".to_owned(), p.into());
            }
            RefDetails::LineColumn(l, c) => {
                mut_out.insert("type".to_owned(), "linecolumn".into());
                mut_out.insert("line".to_owned(), l.into());
                mut_out.insert("column".to_owned(), c.into());
            }
            RefDetails::Header(h) => {
                mut_out.insert("type".to_owned(), "header".into());
                mut_out.insert("header".to_owned(), h.into());
            }
            RefDetails::Anchor(a) => {
                mut_out.insert("type".to_owned(), "anchor".into());
                mut_out.insert("name".to_owned(), a.into());
            }
        }

        Ok(js_value_try_convert_to(mut_out)?)
    }
}

pub struct Ref {
    path: SBPath,
    opt_meta: Option<bool>,
    opt_details: Option<RefDetails>,
}

impl JsValueTryConvertTo for Ref {
    fn js_value_try_convert_to(t: Self) -> crate::errors::JsValueTryConvertToResult<JsValue> {
        let mut mut_out: HashMap<String, JsValue> = HashMap::new();

        mut_out.insert("path".to_owned(), t.path.data.into());
        mut_out.insert("meta".to_owned(), t.opt_meta.into());
        mut_out.insert(
            "details".to_owned(),
            js_value_try_convert_to(t.opt_details)?,
        );

        Ok(js_value_try_convert_to(mut_out)?)
    }
}

pub struct ObjectValue {
    ref_: String,
    tag: String, // main tag
    opt_range: Option<(u64, u64)>,
    opt_tags: Option<Vec<String>>,
    /// implicit or inherited tags (inherited from the page for instance)
    opt_itags: Option<Vec<String>>,
}

impl From<ObjectValue> for HashMap<String, JsValue> {
    fn from(value: ObjectValue) -> Self {
        let mut mut_out: HashMap<String, JsValue> = HashMap::new();

        mut_out.insert("ref".to_owned(), value.ref_.into());
        mut_out.insert("tag".to_owned(), value.tag.into());
        mut_out.insert("range".to_owned(), js_value_convert_to(value.opt_range));
        mut_out.insert("tags".to_owned(), value.opt_tags.into());
        mut_out.insert("itags".to_owned(), value.opt_itags.into());

        mut_out
    }
}

impl JsValueTryConvertTo for ObjectValue {
    fn js_value_try_convert_to(t: Self) -> crate::errors::JsValueTryConvertToResult<JsValue> {
        Ok(js_value_try_convert_to(
            Into::<HashMap<String, JsValue>>::into(t),
        )?)
    }
}

impl JsValueTryConvertFrom for ObjectValue {
    fn js_value_try_convert_from(
        value: &JsValue,
    ) -> crate::errors::JsValueTryConvertFromResult<Self>
    where
        Self: Sized,
    {
        Ok(ObjectValue {
            ref_: try_get_jsvalue_prop::<_>(value, "ref")?,
            tag: try_get_jsvalue_prop::<_>(value, "tag")?,
            opt_range: try_get_jsvalue_prop::<_>(value, "range")?,
            opt_tags: try_get_jsvalue_prop::<_>(value, "tags")?,
            opt_itags: try_get_jsvalue_prop::<_>(value, "itags")?,
        })
    }
}

pub struct ValidatedObject<T: JsValueTryConvertFrom> {
    error: String,
    object: TSIntersect<ObjectValue, T>,
}

impl<T: JsValueTryConvertFrom> JsValueTryConvertFrom for ValidatedObject<T> {
    fn js_value_try_convert_from(
        value: &JsValue,
    ) -> crate::errors::JsValueTryConvertFromResult<Self>
    where
        Self: Sized,
    {
        Ok(ValidatedObject {
            error: try_get_jsvalue_prop::<_>(value, "error")?,
            object: try_get_jsvalue_prop::<_>(value, "object")?,
        })
    }
}

pub struct TaggedObject<T: JsValueTryConvertFrom> {
    tag: String,
    object: TSIntersect<ObjectValue, T>,
}

impl<T: JsValueTryConvertFrom> JsValueTryConvertFrom for TaggedObject<T> {
    fn js_value_try_convert_from(
        value: &JsValue,
    ) -> crate::errors::JsValueTryConvertFromResult<Self>
    where
        Self: Sized,
    {
        Ok(TaggedObject {
            tag: try_get_jsvalue_prop::<_>(value, "tag")?,
            object: try_get_jsvalue_prop::<_>(value, "object")?,
        })
    }
}

#[derive(Debug)]
pub struct AnchorHit {
    pub page: String,
    pub host_tag: String,
}

impl JsValueTryConvertFrom for AnchorHit {
    fn js_value_try_convert_from(
        value: &JsValue,
    ) -> crate::errors::JsValueTryConvertFromResult<Self>
    where
        Self: Sized,
    {
        Ok(AnchorHit {
            page: try_get_jsvalue_prop::<_>(value, "page")?,
            host_tag: try_get_jsvalue_prop::<_>(value, "hostTag")?,
        })
    }
}

pub struct ResolveAnchorData {
    pub page: String,
    pub host_tag: String,
    pub range: (u64, u64),
}

impl JsValueTryConvertFrom for Result<ResolveAnchorData, ResolveAnchorError> {
    fn js_value_try_convert_from(
        value: &JsValue,
    ) -> crate::errors::JsValueTryConvertFromResult<Self>
    where
        Self: Sized,
    {
        let ok = try_get_jsvalue_prop::<bool>(value, "ok")?;

        if ok {
            Ok(Ok(ResolveAnchorData {
                page: try_get_jsvalue_prop::<_>(value, "page")?,
                host_tag: try_get_jsvalue_prop::<_>(value, "hostTag")?,
                range: try_get_jsvalue_prop::<_>(value, "range")?,
            }))
        } else {
            let reason = try_get_jsvalue_prop::<String>(value, "reason")?;

            if reason == "missing" {
                Ok(Err(ResolveAnchorError::ResolveAnchorMissing))
            } else if reason == "duplicate" {
                let hits = try_get_jsvalue_prop::<Vec<AnchorHit>>(value, "hits")?;
                Ok(Err(ResolveAnchorError::ResolveAnchorDuplicate { hits }))
            } else {
                Err(JsValueTryConvertFromError::BadStringEnum { val: reason })
            }
        }
    }
}

/// Use alongside a Vec<ParseTree> with corresponding index
pub struct ParseTree {
    pub opt_type: Option<String>,
    pub opt_from: Option<u64>,
    pub opt_to: Option<u64>,
    pub opt_text: Option<String>,
    pub child_ids: Vec<usize>,
    pub opt_parent_id: Option<usize>,
}

fn parse_tree_from_js_value_non_recur(value: &JsValue) -> JsValueTryConvertFromResult<ParseTree> {
    Ok(ParseTree { 
        opt_type: try_get_jsvalue_prop::<_>(value, "type")?,
        opt_from: try_get_jsvalue_prop::<_>(value, "from")?,
        opt_to: try_get_jsvalue_prop::<_>(value, "to")?,
        opt_text: try_get_jsvalue_prop::<_>(value, "text")?,
        child_ids: vec![], 
        opt_parent_id: None, 
    })
}

/// `mut_nodes` will always be emptied on error
pub fn parse_tree_from_js_value (
    value: &JsValue,
    lim: usize,
    dep: usize,
    mut_nodes: &mut Vec<ParseTree>,
    opt_caller_parent: Option<(&JsValue, usize)>,
) -> JsValueTryConvertFromResult<usize> {
    if dep >= lim {
        mut_nodes.clear();
        Err(JsValueTryConvertFromError::HitRecursionLimit { lim, dep })
    } else {
        let cur_index = mut_nodes.len();

        mut_nodes.push(parse_tree_from_js_value_non_recur(value)?);


        // Ensure the parent is the same

        let opt_raw_parent = try_get_jsvalue_prop::<Option<JsValue>>(value, "parent")?;

        if let Some((caller_raw_parent, parent_index)) = opt_caller_parent {
            if let Some(raw_parent) = opt_raw_parent {
                if raw_parent != *caller_raw_parent {
                    mut_nodes.clear();
                    return Err(JsValueTryConvertFromError::InvalidParent)
                } else {
                    mut_nodes[cur_index].opt_parent_id = Some(parent_index);
                }
            } else {
                mut_nodes.clear();
                return Err(JsValueTryConvertFromError::ExpectedParent)
            }
        } 

        // process each child and add it to mut_nodes

        let opt_raw_children = try_get_jsvalue_prop::<Option<Vec<JsValue>>>(value, "children")?;

        if let Some(raw_children) = opt_raw_children {
            for raw_child in raw_children {
                let id = parse_tree_from_js_value(&raw_child, lim, dep + 1, mut_nodes, Some((value, cur_index)))?;
                mut_nodes[cur_index].child_ids.push(id);
            }
        }

        Ok(cur_index)
    }
}

fn parse_tree_to_js_values_non_relational(node: &ParseTree) -> JsValueTryConvertToResult<JsValue> {
    let mut mut_out: HashMap<String, JsValue> = HashMap::new();

    mut_out.insert("type".to_owned(), node.opt_type.clone().into());
    mut_out.insert("from".to_owned(), node.opt_from.into());
    mut_out.insert("to".to_owned(), node.opt_to.into());
    mut_out.insert("text".to_owned(), node.opt_text.clone().into());

    Ok(js_value_try_convert_to(mut_out)?)
}

/// `partial_raw_nodes` should include all properties except children and parent.
fn assign_parent_child_relations_for_js_value_tree(nodes: &[ParseTree], mut_partial_raw_nodes: &mut [JsValue]) -> JsValueTryConvertToResult<()> {
    assert!(nodes.len() == mut_partial_raw_nodes.len());
    
    for (i, parent) in nodes.iter().enumerate() {
        let raw_parent = &mut_partial_raw_nodes[i];

        // create the children array

        let raw_children_arr = js_sys::Array::new();

        let success = js_sys::Reflect::set(&raw_parent, &"children".into(), &raw_children_arr).map_err(|err| {
            JsValueTryConvertToError::ReflectSetError {
                prop: "children".into(),
                err,
            }
        })?;

        if !success {
            return Err(JsValueTryConvertToError::ReflectSetFailSignal);
        }

        // assign each child to the parent, and the parent to each child

        for j in &parent.child_ids {
            let raw_child = &mut_partial_raw_nodes[*j];

            raw_children_arr.push(&raw_child);

            let success = js_sys::Reflect::set(raw_child, &"parent".into(), raw_parent).map_err(|err| {
                JsValueTryConvertToError::ReflectSetError {
                    prop: "children".into(),
                    err,
                }
            })?;

            if !success {
                return Err(JsValueTryConvertToError::ReflectSetFailSignal);
            }
        }
    }

    Ok(())
}

pub fn parse_tree_to_js_value(nodes: &[ParseTree]) -> JsValueTryConvertToResult<JsValue> {
    let mut mut_js_values = nodes
        .into_iter()
        .map(parse_tree_to_js_values_non_relational)
        .collect::<Result<Vec<_>, _>>()?;

    assign_parent_child_relations_for_js_value_tree(nodes, &mut mut_js_values)?;
    
    // Now the root should suffice to get access to the entire tree
    Ok(mut_js_values[0].clone())
}

pub struct RunData {
    pub stdout: String,
    pub stderr: String,
    pub code: u64,
}

impl JsValueTryConvertFrom for RunData {
    fn js_value_try_convert_from(value: &JsValue) -> JsValueTryConvertFromResult<Self>
    where
        Self: Sized {
        Ok(RunData {
            stdout: try_get_jsvalue_prop::<_>(value, "stdout")?,
            stderr: try_get_jsvalue_prop::<_>(value, "stderr")?,
            code: try_get_jsvalue_prop::<_>(value, "code")?,
        })
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    mod sb_datetime_to_fro_str_tests {

        use super::*;

        #[test]
        fn test_inverse() {
            fn do_test(formatted: &str) {
                assert_eq!(
                    format!("{}", formatted.parse::<SBDateTime>().unwrap()),
                    formatted.trim()
                )
            }

            do_test("2026-05-29T12:34:56.789");
        }
    }
}
