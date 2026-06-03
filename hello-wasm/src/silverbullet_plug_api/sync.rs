//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/sync.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.
//!
//! Syscalls that interact with the sync engine (when the client runs in Sync mode)

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        /**
         * Checks if an initial sync has completed
         */
        #[wasm_bindgen(js_namespace = "sync")]
        pub async fn hasInitialSyncCompleted() -> bool;

        /**
         * Syncs a file immediately. Sync would happen automatically, but this prioritizes the file.
         * @param path the path to the file to sync
         */
        #[wasm_bindgen(js_namespace = "sync")]
        pub async fn performFileSync(path: &str);

        /**
         * Performs an immediate full sync.
         */
        #[wasm_bindgen(js_namespace = "sync")]
        pub async fn performSpaceSync() -> f64;
    }
}

/**
 * Checks if an initial sync has completed
 */
pub async fn has_initial_sync_completed() -> bool {
    imported::hasInitialSyncCompleted().await
}

/**
 * Syncs a file immediately. Sync would happen automatically, but this prioritizes the file.
 * @param path the path to the file to sync
 */
pub async fn perform_file_sync(path: &str) {
    imported::performFileSync(path).await
}

/**
 * Performs an immediate full sync.
 */
pub async fn perform_space_sync() -> f64 {
    imported::performSpaceSync().await
}
