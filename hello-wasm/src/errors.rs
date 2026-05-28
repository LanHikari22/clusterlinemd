error_set::error_set!(
    /// General error of the SilverBulletSysCalls module.
    SilverBulletSysCallsError :=
        SBPlugApiInternalError

    /// This error only occurs if the module has a bug.
    SBPlugApiInternalError := {
        SBPathCreateError,

        #[display("failed to convert value to {ty}")]
        SBPlugApiCallsInternalTypeConvertError{ty: &'static str},
    }
        || JsValueConvertError
        || PageMetaConvertError

    PageMetaConvertError := {
        #[display("Expected a correct ReadWriteStatus value but got {value}")]
        PageMetaConvertInvalidReadWriteStatus{value: String},
    } || JsValueConvertError

    JsValueConvertError := {
        #[display("Getting the property {prop} resulted in JsValue error {err:?}")]
        JsValueConvertReflectGetError{prop: String, err: wasm_bindgen::JsValue},

        #[display("failed to convert JsValue to {ty}")]
        JsValueConvertTypeError{ty: &'static str},

        #[display("failed to convert JsValue to {ty} with message {message}")]
        JsValueConvertTryFromError{ty: &'static str, message: String},
    }

);

pub type SBPlugapiInternalResult<T> = Result<T, SBPlugApiInternalError>;
pub type JsValueConvertResult<T> = Result<T, JsValueConvertError>;