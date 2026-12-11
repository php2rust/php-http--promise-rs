//! The phpspec specs of php-http/promise, one module per spec class.
//!
//! Upstream: none

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test code: a panic is a test failure"
)]

mod fulfilled_promise_spec;
mod rejected_promise_spec;
mod support;
