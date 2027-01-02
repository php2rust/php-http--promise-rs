//! Port of php-http/promise: the `Http\Promise\Promise` interface with its
//! fulfilled and rejected promises.
//!
//! Values and exceptions are PHP values ([`Value`](php2rs_compatibility_tools::value::Value)): a callback
//! gets one and returns one, or throws one (`Err`). A promise is a PHP
//! object too, so it can be the value of another promise.
//!
//! php-http/promise copyright (c) 2015-2016 PHP HTTP Team; MIT.
//!
//! Upstream: none

#![forbid(unsafe_code)]

pub mod fulfilled_promise;
pub mod promise;
pub mod rejected_promise;

pub use fulfilled_promise::FulfilledPromise;
pub use promise::{
    Callback, FULFILLED, PENDING, PROMISE_INTERFACE, Promise, PromiseRef, REJECTED, State, Throws,
    as_promise, callback,
};
pub use rejected_promise::RejectedPromise;
