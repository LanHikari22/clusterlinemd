//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/sync.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.
//!
//! Syscalls that interact with the sync engine (when the client runs in Sync mode)

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "sync")]
        pub fn hasInitialSyncCompleted() -> js_sys::Promise<bool>;
        #[wasm_bindgen(js_namespace = "sync")]
        pub fn performFileSync(path: &str) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "sync")]
        pub fn performSpaceSync() -> js_sys::Promise<f64>;
    }
}

/**
 * Checks if an initial sync has completed
 */
pub async fn has_initial_sync_completed() -> bool {
    imported::hasInitialSyncCompleted().await.unwrap()
}

/**
 * Syncs a file immediately. Sync would happen automatically, but this prioritizes the file.
 * @param path the path to the file to sync
 */
pub async fn perform_file_sync(path: &str) {
    imported::performFileSync(path).await.unwrap()
}

/**
 * Performs an immediate full sync.
 */
pub async fn perform_space_sync() -> f64 {
    imported::performSpaceSync().await.unwrap()
}
