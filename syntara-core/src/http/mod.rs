//! HTTP layer: routing, request/response helpers, and middleware.
//!
//! These modules are also re-exported at the crate root (`syntara_core::router`,
//! `syntara_core::request`, `syntara_core::response`, `syntara_core::middleware`)
//! for backward compatibility; new code can use either path.

pub mod middleware;
pub mod request;
pub mod response;
pub mod router;
