//! Text that has to fit (Blitz has no `line-clamp`, and its `text-overflow: ellipsis` cuts only
//! the end of one line), and text a person typed.

pub mod base;
pub mod clip;
pub mod typed;
