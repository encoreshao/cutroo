//! Cutroo: find good talks, turn them into short videos, prepare the publish text.

/// Where `cutroo serve` listens unless told otherwise.
pub const DEFAULT_PORT: u16 = 7788;

pub mod api;
pub mod creator;
pub mod import;
pub mod settings;
pub mod support;
