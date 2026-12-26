//! Port of Http\Promise\FulfilledPromise: a promise already fulfilled
//! with a value.
//!
//! Upstream: php-http/promise src/FulfilledPromise.php

#![expect(
    clippy::disallowed_types,
    reason = "a PHP object is a handle: `then()` without a callback returns the same instance"
)]

use std::fmt;
use std::sync::{Arc, Weak};

use php2rs_compatibility_tools::value as php_value;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};

use crate::promise::{
    Callback, PROMISE_INTERFACE, PROMISE_METHODS, Promise, PromiseRef, State, Throws,
    call_promise_method, is_exception,
};
use crate::rejected_promise::RejectedPromise;

/// `Http\Promise\FulfilledPromise`.
pub struct FulfilledPromise {
    result: Value,
    this: Weak<Self>,
}

impl FulfilledPromise {
    /// `Http\Promise\FulfilledPromise`.
    pub const CLASS: &'static str = "Http\\Promise\\FulfilledPromise";

    /// `new FulfilledPromise($result)`.
    pub fn new(result: Value) -> Arc<Self> {
        Arc::new_cyclic(|this| Self {
            result,
            this: this.clone(),
        })
    }

    fn arc(&self) -> Option<Arc<Self>> {
        self.this.upgrade()
    }
}

impl fmt::Debug for FulfilledPromise {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(Self::CLASS)
    }
}

impl Promise for FulfilledPromise {
    /// `then($onFulfilled)`: itself without a callback; else a fulfilled
    /// promise of the callback's result, or a rejected one when it throws
    /// an `\Exception` (an `\Error` goes through).
    fn then(
        &self,
        on_fulfilled: Option<Callback>,
        _on_rejected: Option<Callback>,
    ) -> Throws<PromiseRef> {
        let Some(on_fulfilled) = on_fulfilled else {
            return Ok(self.arc().map_or_else(
                || Self::new(self.result.clone()) as PromiseRef,
                |this| this as PromiseRef,
            ));
        };
        match on_fulfilled(self.result.clone()) {
            Ok(result) => Ok(Self::new(result)),
            Err(e) if is_exception(&e) => Ok(RejectedPromise::new(e)),
            Err(e) => Err(e),
        }
    }

    fn get_state(&self) -> State {
        State::Fulfilled
    }

    fn wait(&self, unwrap: bool) -> Throws<Value> {
        Ok(if unwrap {
            self.result.clone()
        } else {
            Value::Null
        })
    }

    fn to_value(&self) -> Value {
        self.arc()
            .map_or(Value::Null, |this| Value::Object(this as php_value::Object))
    }
}

impl PhpObject for FulfilledPromise {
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
