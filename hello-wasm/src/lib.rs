mod errors;
mod util;
mod silverbullet_plug_api;

use wasm_bindgen::prelude::*;

use crate::silverbullet_plug_api::{editor::flash_notification, types::index::NotificationType};


#[wasm_bindgen]
pub async fn greet() {
    flash_notification("Hello Rust!", NotificationType::Info).await;
}

#[wasm_bindgen]
pub fn calc(a: u32, b: u32) -> u32 {
    a + 2 * b
}