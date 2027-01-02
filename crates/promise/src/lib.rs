//! An unofficial Rust port of
//! [php-http/promise](https://github.com/php-http/promise) 1.3.1: the promise
//! interface of `HTTPlug`, with its fulfilled and rejected promises.
//!
//! ```
//! use php2rs_compatibility_tools::value::Value;
//! use php2rs_php_http_promise::{FulfilledPromise, Promise, State, callback};
//!
//! let promise = FulfilledPromise::new(Value::from(20));
//! let next = promise.then(
//!     Some(callback(|value| match value {
//!         Value::Int(number) => Ok(Value::from(number + 1)),
//!         other => Ok(other),
//!     })),
//!     None,
//! )?;
//! assert_eq!(next.get_state(), State::Fulfilled);
//! assert_eq!(next.wait(true)?, Value::from(21));
//! # Ok::<(), Value>(())
//! ```
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/php-http--promise-rs/blob/main/docs/differences.md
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
