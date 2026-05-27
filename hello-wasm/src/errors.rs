error_set::error_set!(
    /// General error of the SilverBulletSysCalls module.
    SilverBulletSysCallsError :=
        SilverBulletSysCallsInternalError

    /// This error only occurs if the module has a bug.
    SilverBulletSysCallsInternalError :=
        JsValueConvertError

    PageMetaConvertError := {
        #[display("Expected a correct ReadWriteStatus value but got {value}")]
        PageMetaConvertInvalidReadWriteStatus{value: String},
    } || JsValueConvertError

    JsValueConvertError := {
        #[display("Getting the property {prop} resulted in JsValue error {err:?}")]
        JsValueConvertReflectGetError{prop: String, err: wasm_bindgen::JsValue},

        #[display("failed to convert JsValue to {ty}")]
        JsValueConvertTypeError{ty: &'static str},
    }

);

pub type SilverBulletSysCallsInternalResult<T> = Result<T, SilverBulletSysCallsInternalError>;
pub type JsValueConvertResult<T> = Result<T, JsValueConvertError>;