//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/code_widget.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "code_widget")]
        pub fn refreshAll() -> js_sys::Promise<()>;
    }
}

/**
 * Refreshes all code widgets on the page that support it.
 */
pub async fn refresh_all() {
    imported::refreshAll().await.unwrap()
}
