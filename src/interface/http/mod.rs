//! Shared HTTP helpers.

mod dto;
mod error;
mod extractors;

pub use crate::application::ports::Principal;

pub use dto::*;
pub use error::ApiError;
pub use extractors::{etag_response, no_content, IfMatch, SafeJson};
