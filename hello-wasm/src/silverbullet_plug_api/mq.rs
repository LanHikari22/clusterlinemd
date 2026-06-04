//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/mq.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.
//!
//! Implements a simple Message Queue system.

use tap::prelude::*;
use wasm_bindgen::JsValue;

use crate::{
    errors::inv, silverbullet_plug_api::types::datastore::MQStats,
    util::js_value_conv::js_value_try_convert_from,
};

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "mq")]
        pub fn send(queue: &str, body: JsValue) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "mq")]
        pub fn batchSend(queue: &str, bodies: Vec<JsValue>) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "mq")]
        pub fn flushQueue(queue: &str) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "mq")]
        pub fn flushAllQueues() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "mq")]
        pub fn ack(queue: &str, id: &str) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "mq")]
        pub fn batchAck(queue: &str, ids: Vec<String>) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "mq")]
        pub fn getQueueStats(opt_queue: Option<String>) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "mq")]
        pub fn awaitEmptyQueue(queue: &str) -> js_sys::Promise<()>;
    }
}

/**
 * Sends a message to a queue.
 * @param queue the name of the queue to send the message to
 * @param body the body of the message to send
 */
pub async fn send(queue: &str, body: JsValue) {
    imported::send(queue, body).await.unwrap()
}

/**
 * Sends a batch of messages to a queue.
 * @param queue the name of the queue
 * @param bodies the bodies of the messages to send
 */
pub async fn batch_send(queue: &str, bodies: Vec<JsValue>) {
    imported::batchSend(queue, bodies).await.unwrap()
}

/**
 * Flushes all messages from a queue.
 * @param queue the name of the queue to subscribe to
 */
pub async fn flush_queue(queue: &str) {
    imported::flushQueue(queue).await.unwrap()
}

/**
 * Flushes all messages from all queues.
 */
pub async fn flush_all_queues() {
    imported::flushAllQueues().await.unwrap()
}

/**
 * Acknowledges a message from a queue, in case it needs to be explicitly acknowledged.
 * @param queue the name of the queue the message came from
 * @param id the id of the message to acknowledge
 */
pub async fn ack(queue: &str, id: &str) {
    imported::ack(queue, id).await.unwrap()
}

/**
 * Acknowledges a batch of messages from a queue, in case they need to be explicitly acknowledged.
 * @param queue the name of the queue the messages came from
 * @param ids the ids of the messages to acknowledge
 */
pub async fn batch_ack(queue: &str, ids: Vec<String>) {
    imported::batchAck(queue, ids).await.unwrap()
}

/**
 * Retrieves stats on a particular queue.
 * @param opt_queue the name of the queue, if available
 */
pub async fn get_queue_stats(opt_queue: Option<String>) -> MQStats {
    imported::getQueueStats(opt_queue)
        .await
        .unwrap()
        .pipe(|jv| inv(js_value_try_convert_from(&jv)))
}

/**
 * Waits for a queue to become empty.
 * @param queue the name of the queue
 */
pub async fn await_empty_queue(queue: &str) {
    imported::awaitEmptyQueue(queue).await.unwrap()
}
