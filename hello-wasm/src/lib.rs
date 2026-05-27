mod errors;
mod utils;
mod silverbullet_syscalls;

use wasm_bindgen::prelude::*;

use crate::silverbullet_syscalls::editor::{NotificationType, flash_notification};



#[wasm_bindgen]
pub async fn greet() {
    flash_notification("Welcome to Rust!", NotificationType::Info).await;
}

#[wasm_bindgen]
pub fn calc(a: u32, b: u32) -> u32 {
    a + 2 * b
}