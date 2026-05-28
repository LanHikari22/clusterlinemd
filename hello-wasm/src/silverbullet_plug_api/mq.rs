//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/mq.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.
//!
//! Implements a simple Message Queue system.

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        /**
         * Sends a message to a queue.
         * @param queue the name of the queue to send the message to
         * @param body the body of the message to send
         */
        #[wasm_bindgen(js_namespace = "mq")]
        pub async fn send(queue: &str, body: JsValue);

        /**
         * Sends a batch of messages to a queue.
         * @param queue the name of the queue
         * @param bodies the bodies of the messages to send
         */
        #[wasm_bindgen(js_namespace = "mq")]
        pub async fn batchSend(queue: &str, bodies: Vec<JsValue>);

        /**
         * Flushes all messages from a queue.
         * @param queue the name of the queue to subscribe to
         */
        #[wasm_bindgen(js_namespace = "mq")]
        pub async fn flushQueue(queue: &str);

        /**
         * Flushes all messages from all queues.
         */
        #[wasm_bindgen(js_namespace = "mq")]
        pub async fn flushAllQueues();

        /**
         * Acknowledges a message from a queue, in case it needs to be explicitly acknowledged.
         * @param queue the name of the queue the message came from
         * @param id the id of the message to acknowledge
         */
        #[wasm_bindgen(js_namespace = "mq")]
        pub async fn ack(queue: &str, id: &str);

        /**
         * Acknowledges a batch of messages from a queue, in case they need to be explicitly acknowledged.
         * @param queue the name of the queue the messages came from
         * @param ids the ids of the messages to acknowledge
         */
        #[wasm_bindgen(js_namespace = "mq")]
        pub async fn batchAck(queue: &str, ids: Vec<String>);

        /**
         * Retrieves stats on a particular queue.
         * @param queue the name of the queue
         */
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
