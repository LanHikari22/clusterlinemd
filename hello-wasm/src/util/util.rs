#![allow(dead_code)]

pub fn set_panic_hook() {
    // When the `console_error_panic_hook` feature is enabled, we can call the
    // `set_panic_hook` function at least once during initialization, and then
    // we will get better error messages if our code ever panics.
    //
    // For more details see
    // https://github.com/rustwasm/console_error_panic_hook#readme
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

/// composes f o g : A -> C
pub fn comp<A, B, C>(f: impl Fn(B) -> C, g: impl Fn(A) -> B) -> impl Fn(A) -> C {
    move |a| f(g(a))
}

/// composes f o g : A -> C
pub fn comp_dyn<A, B, C>(f: impl Fn(B) -> C + 'static, g: impl Fn(A) -> B + 'static) -> Box<dyn Fn(A) -> C> {
    Box::new(move |a| f(g(a)))
}

pub fn res_some<A, E>(res: Result<A, E>) -> Result<Option<A>, E> {
    match res {
        Ok(a) => Ok(Some(a)),
        Err(e) => Err(e),
    }
}