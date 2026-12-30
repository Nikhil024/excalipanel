//! A page has nowhere safe for secrets, so it keeps none.

pub fn lock(_: &str) -> Option<String> {
    None
}

pub fn unlock(_: &str) -> Option<String> {
    None
}
