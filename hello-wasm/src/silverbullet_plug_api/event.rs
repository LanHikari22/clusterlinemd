//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/event.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.
//!
//! Exposes the SilverBullet event bus.

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        /**
         * Triggers an event on the SilverBullet event bus.
         * This can be used to implement an RPC-style system too, because event handlers can return values,
         * which are then accumulated in an array and returned to the caller.
         * @param eventName the name of the event to trigger
         * @param data payload to send with the event
         * @param timeout optional timeout in milliseconds to wait for a response
         * @returns an array of responses from the event handlers (if any)
         */
        #[wasm_bindgen(js_namespace = "event")]
        pub async fn dispatchEvent(
            eventName: &str,
            data: JsValue,
            opt_timeout: Option<f64>,
        ) -> Vec<JsValue>;
        /**
         * List all events currently registered (listened to) on the SilverBullet event bus.
         * @returns an array of event names
         */
        #[wasm_bindgen(js_namespace = "event")]
        pub async fn listEvents() -> Vec<String>;
    }
}
