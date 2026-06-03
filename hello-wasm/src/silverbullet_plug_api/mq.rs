//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/mq.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.
//!
//! Implements a simple Message Queue system.

use tap::prelude::*;
use wasm_bindgen::JsValue;

use crate::{errors::inv, silverbullet_plug_api::types::datastore::MQStats, util::js_value_conv::{js_value_try_convert_from, js_value_try_convert_to}};

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "mq")]
        pub async fn send(queue: &str, body: JsValue);
        #[wasm_bindgen(js_namespace = "mq")]
        pub async fn batchSend(queue: &str, bodies: Vec<JsValue>);
        #[wasm_bindgen(js_namespace = "mq")]
        pub async fn flushQueue(queue: &str);
        #[wasm_bindgen(js_namespace = "mq")]
        pub async fn flushAllQueues();
        #[wasm_bindgen(js_namespace = "mq")]
        pub async fn ack(queue: &str, id: &str);
        #[wasm_bindgen(js_namespace = "mq")]
        pub async fn batchAck(queue: &str, ids: Vec<String>);
        #[wasm_bindgen(js_namespace = "mq")]
        pub async fn getQueueStats(opt_queue: Option<String>) -> JsValue;

        /**
         * Waits for a queue to become empty.
         * @param queue the name of the queue
         */
        #[wasm_bindgen(js_namespace = "mq")]
        pub async fn awaitEmptyQueue(queue: &str);

    }
}

/**
 * Sends a message to a queue.
 * @param queue the name of the queue to send the message to
 * @param body the body of the message to send
 */
pub async fn send(queue: &str, body: JsValue) {
    imported::send(queue, body).await
}

/**
 * Sends a batch of messages to a queue.
 * @param queue the name of the queue
 * @param bodies the bodies of the messages to send
 */
pub async fn batch_send(queue: &str, bodies: Vec<JsValue>) {
    imported::batchSend(queue, bodies).await
}

/**
 * Flushes all messages from a queue.
 * @param queue the name of the queue to subscribe to
 */
pub async fn flush_queue(queue: &str) {
    imported::flushQueue(queue).await
}

/**
 * Flushes all messages from all queues.
 */
pub async fn flush_all_queues() {
    imported::flushAllQueues().await
}

/**
 * Acknowledges a message from a queue, in case it needs to be explicitly acknowledged.
 * @param queue the name of the queue the message came from
 * @param id the id of the message to acknowledge
 */
pub async fn ack(queue: &str, id: &str) {
    imported::ack(queue, id).await
}

/**
 * Acknowledges a batch of messages from a queue, in case they need to be explicitly acknowledged.
 * @param queue the name of the queue the messages came from
 * @param ids the ids of the messages to acknowledge
 */
pub async fn batch_ack(queue: &str, ids: Vec<String>) {
    imported::batchAck(queue, ids).await
}


/**
 * Retrieves stats on a particular queue.
 * @param opt_queue the name of the queue, if available
 */
pub async fn get_queue_stats(opt_queue: Option<String>) -> MQStats {
    imported::getQueueStats(opt_queue).await
        .pipe(|jv| inv(js_value_try_convert_from(&jv)))
}


/**
 * Waits for a queue to become empty.
 * @param queue the name of the queue
 */
pub async fn await_empty_queue(queue: &str) {
    imported::awaitEmptyQueue(queue).await
}