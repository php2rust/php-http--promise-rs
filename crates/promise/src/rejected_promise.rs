//! Port of Http\Promise\RejectedPromise: a promise already rejected with
//! an exception.
//!
//! Upstream: php-http/promise src/RejectedPromise.php

#![expect(
    clippy::disallowed_types,
    reason = "a PHP object is a handle: `then()` without a callback returns the same instance"
)]

use std::fmt;
use std::sync::{Arc, Weak};

use php2rs_compatibility_tools::value as php_value;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};

use crate::fulfilled_promise::FulfilledPromise;
use crate::promise::{
    Callback, PROMISE_INTERFACE, PROMISE_METHODS, Promise, PromiseRef, State, Throws,
    call_promise_method, is_exception,
};

/// `Http\Promise\RejectedPromise`.
pub struct RejectedPromise {
    exception: Value,
    this: Weak<Self>,
}

impl RejectedPromise {
    /// `Http\Promise\RejectedPromise`.
    pub const CLASS: &'static str = "Http\\Promise\\RejectedPromise";

    /// `new RejectedPromise($exception)`: the exception is a `\Throwable`.
    pub fn new(exception: Value) -> Arc<Self> {
        Arc::new_cyclic(|this| Self {
            exception,
            this: this.clone(),
        })
    }

    fn arc(&self) -> Option<Arc<Self>> {
        self.this.upgrade()
    }
}

impl fmt::Debug for RejectedPromise {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(Self::CLASS)
    }
}

impl Promise for RejectedPromise {
    /// `then(null, $onRejected)`: itself without a callback; else a
    /// fulfilled promise of the callback's result, or a rejected one when
    /// it throws an `\Exception` (an `\Error` goes through).
    fn then(
        &self,
        _on_fulfilled: Option<Callback>,
        on_rejected: Option<Callback>,
    ) -> Throws<PromiseRef> {
        let Some(on_rejected) = on_rejected else {
            return Ok(self.arc().map_or_else(
                || Self::new(self.exception.clone()) as PromiseRef,
                |this| this as PromiseRef,
            ));
        };
        match on_rejected(self.exception.clone()) {
            Ok(result) => Ok(FulfilledPromise::new(result)),
            Err(e) if is_exception(&e) => Ok(Self::new(e)),
            Err(e) => Err(e),
        }
    }

    fn get_state(&self) -> State {
        State::Rejected
    }

    fn wait(&self, unwrap: bool) -> Throws<Value> {
        if unwrap {
            return Err(self.exception.clone());
        }
        Ok(Value::Null)
    }

    fn to_value(&self) -> Value {
        self.arc()
            .map_or(Value::Null, |this| Value::Object(this as php_value::Object))
    }
}

impl PhpObject for RejectedPromise {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        matches!(
            class.trim_start_matches('\\'),
            Self::CLASS | PROMISE_INTERFACE
        )
    }

    fn methods(&self) -> Vec<String> {
        PROMISE_METHODS.iter().map(|m| (*m).to_owned()).collect()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        call_promise_method(self, Self::CLASS, name, arguments)
    }
}
