use strum::ParseError as StrumParseError;

error_set::error_set!(
    /* ----------------------------------------------------------------------------------------- */
    /* Module: ./util/js_value_conv.rs */
    /* ----------------------------------------------------------------------------------------- */

    JsValueTryConvertFromError := {
        #[display("Getting the property {prop} resulted in JsValue error {err:?}")]
        ReflectGetError{prop: String, err: wasm_bindgen::JsValue},

        #[display("Getting the keys for a JsValue resulted in an error {err:?}")]
        ReflectKeysError{err: wasm_bindgen::JsValue},

        #[display("failed to convert JsValue to {ty}")]
        TypeError{ty: &'static str},

        #[display("failed to convert JsValue to {ty} with message {message}")]
        TryFromError{ty: &'static str, message: String},

        #[display("Expected tuple to have {exp} entries not {act}")]
        TupleSizeError{act: usize, exp: usize},

        #[display("This string value is not a supported enum variant: {val}")]
        BadStringEnum{val: String},

        #[display("Hit recursion limit {lim} at depth {dep}")]
        HitRecursionLimit{lim: usize, dep: usize},

        ExpectedParent,

        InvalidParent,

        (StrumParseError),
    }

    JsValueTryConvertToError := {
        #[display("Setting the property {prop} resulted in JsValue error {err:?}")]
        ReflectSetError{prop: String, err: wasm_bindgen::JsValue},

        ReflectSetFailSignal,

        ArrayLargerThanU32,

        DuplicateIntersectMembersUnsupported,

    }


    /* ----------------------------------------------------------------------------------------- */
    /* Module: ./silverbullet_plug_api */
    /* ----------------------------------------------------------------------------------------- */

    /// General error of the SilverBulletSysCalls module.
    // SBPlugApiError :=

    PageMetaConvertError :=
        JsValueTryConvertFromError
        || SBDateTimeParseError
    
    ResolveAnchorError := {
        ResolveAnchorMissing,

        #[display("Got duplicate anchor hits: {hits:?}")]
        ResolveAnchorDuplicate{hits: Vec<crate::silverbullet_plug_api::types::index::AnchorHit> },
    }

    SBDateTimeParseError := {
        #[display("Syntax needs to conform to YYYY-MM-DDThh:mm:ss.sss: {reason}")]
        InvalidSyntax{reason: &'static str},

        (std::num::ParseIntError),
    }
        || FinU32Error
        || FinU32NzIncError

    /* ----------------------------------------------------------------------------------------- */
    /* Module: ./util/basic_types.rs */
    /* ----------------------------------------------------------------------------------------- */

    U32NzError := {
        #[display("Must be a Non-zero unsigned 32-bit integer")]
        U32NzError,
    }

    FinU32Error := {
        #[display("{data} as Fin32<{m}> Must be < {m}")]
        Fin32Error{data: u32, m: u32 },
    }

    FinU32NzError := {
        #[display("{data} as Fin32<{m}> Must be >= 1 and < {m}")]
        Fin32NzError{data: u32, m: u32 },
    }

    FinU32NzIncError := {
        #[display("{data} as Fin32<{m}> Must be >= 1 and <= {m}")]
        Fin32NzIncError{data: u32, m: u32 },
    }

    // -----------------------------------------------------------------------------------------
    // Module: ./plug/cluster.rs
    // -----------------------------------------------------------------------------------------

    ClusterlinePageRecordParseError := {
        #[display("Expected valid Clusterline path format. Reason: {reason}")]
        ClusterlineInvalidPathFormat{ _line: u32, reason: &'static str},
        MainNoteNameNotClusterName,
        InvalidYearRange,
        InvalidYear(std::num::ParseIntError),
    } || IndexedNameParseError

    IndexedNameParseError := {
        InvalidIndexedNameFormat,
        InvalidIndexedNameIndex(std::num::ParseIntError),
    }


);

/* ----------------------------------------------------------------------------------------- */
/* Module: ./silverbullet_plug_api */
/* ----------------------------------------------------------------------------------------- */


pub type JsValueTryConvertFromResult<T> = Result<T, JsValueTryConvertFromError>;
pub type JsValueTryConvertToResult<T> = Result<T, JsValueTryConvertToError>;

/* ----------------------------------------------------------------------------------------- */
/* Module: ./util/basic_types.rs */
/* ----------------------------------------------------------------------------------------- */




/* ----------------------------------------------------------------------------------------- */

/// Signals that it must not fail under program invariant conditions.
/// 
/// Only use when failure is insensitive to environment and input
pub fn inv<T, E: std::fmt::Debug>(r: Result<T, E>) -> T {
    r.unwrap()
}


/// Signals that it must not fail under program invariant conditions.
/// 
/// Only use when failure is insensitive to environment and input
pub fn oinv<T>(o: Option<T>) -> T {
    o.unwrap()
}