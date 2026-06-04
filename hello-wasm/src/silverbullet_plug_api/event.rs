//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/event.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.
//!
//! Exposes the SilverBullet event bus.

use wasm_bindgen::JsValue;

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "event")]
        pub fn dispatchEvent(
            eventName: &str,
            data: JsValue,
            timeout: Option<f64>,
        ) -> js_sys::Promise<Vec<JsValue>>;
        #[wasm_bindgen(js_namespace = "event")]
        pub fn listEvents() -> js_sys::Promise<Vec<String>>;
    }
}

/**
 * Triggers an event on the SilverBullet event bus.
 * This can be used to implement an RPC-style system too, because event handlers can return values,
 * which are then accumulated in an array and returned to the caller.
 * @param eventName the name of the event to trigger
 * @param data payload to send with the event
 * @param timeout optional timeout in milliseconds to wait for a response
 * @returns an array of responses from the event handlers (if any)
 */
pub async fn dispatch_event(
    event_name: &str,
    data: JsValue,
    opt_timeout: Option<f64>,
) -> Vec<JsValue> {
    imported::dispatchEvent(event_name, data, opt_timeout)
        .await
        .unwrap()
}
/**
 * List all events currently registered (listened to) on the SilverBullet event bus.
 * @returns an array of event names
 */
pub async fn list_events() -> Vec<String> {
    imported::listEvents().await.unwrap()
}
