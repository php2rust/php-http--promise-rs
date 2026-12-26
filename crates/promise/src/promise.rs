//! Port of Http\Promise\Promise: the promise interface, its states and
//! callbacks, and promises as PHP values.
//!
//! A promise is a PHP object: every promise type is also a [`PhpObject`],
//! and [`Promise::to_value`] gives the same object as a value. Called as
//! PHP methods ([`PhpObject::call_method`]), `then()`, `getState()` and
//! `wait()` take PHP callables, so other promise libraries (Guzzle's
//! `Create::promiseFor()`) can use one as a thenable. [`as_promise`]
//! answers `$value instanceof Promise` and gives the promise back.
//!
//! Upstream: php-http/promise src/Promise.php

#![expect(
    clippy::disallowed_types,
    reason = "PHP objects are handles: promises and callables are shared by every copy, as in PHP"
)]

use std::any::Any;
use std::sync::{Arc, Mutex};
use std::{fmt, ptr};

use php2rs_compatibility_tools::value as php_value;
use php2rs_compatibility_tools::value::object::Closure;
use php2rs_compatibility_tools::value::{Object, PhpObject, Thrown, Value};

use crate::fulfilled_promise::FulfilledPromise;
use crate::rejected_promise::RejectedPromise;

/// `Http\Promise\Promise`.
pub const PROMISE_INTERFACE: &str = "Http\\Promise\\Promise";

/// `Promise::PENDING`.
pub const PENDING: &str = "pending";
/// `Promise::FULFILLED`.
pub const FULFILLED: &str = "fulfilled";
/// `Promise::REJECTED`.
pub const REJECTED: &str = "rejected";

/// The three states of a promise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// [`PENDING`].
    Pending,
    /// [`FULFILLED`].
    Fulfilled,
    /// [`REJECTED`].
    Rejected,
}

impl State {
    /// The state's string, as `getState()` returns it.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => PENDING,
            Self::Fulfilled => FULFILLED,
            Self::Rejected => REJECTED,
        }
    }
}

impl fmt::Display for State {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A result, or what PHP threw: the thrown object as a value.
pub type Throws<T> = Result<T, Value>;

/// An `onFulfilled` or `onRejected` callable: it gets the value or the
/// exception and returns the next value, or throws.
pub type Callback = Arc<dyn Fn(Value) -> Throws<Value> + Send + Sync>;

/// A callback from a closure.
pub fn callback(f: impl Fn(Value) -> Throws<Value> + Send + Sync + 'static) -> Callback {
    Arc::new(f)
}

/// A promise, as PHP holds a `Promise`.
pub type PromiseRef = Arc<dyn Promise>;

/// `Http\Promise\Promise`: a promise represents a single result of an
/// asynchronous operation; it is not necessarily available at a specific
/// time.
pub trait Promise: PhpObject {
    /// `then($onFulfilled, $onRejected)`: a new promise for the result of
    /// the callback that runs.
    ///
    /// # Errors
    ///
    /// What a callback throws that the promise does not catch.
    fn then(
        &self,
        on_fulfilled: Option<Callback>,
        on_rejected: Option<Callback>,
    ) -> Throws<PromiseRef>;

    /// `getState()`.
    fn get_state(&self) -> State;

    /// `wait($unwrap)`: the value when unwrapping, else `null`.
    ///
    /// # Errors
    ///
    /// The exception of a rejected promise, when unwrapping.
    fn wait(&self, unwrap: bool) -> Throws<Value>;

    /// The promise as a PHP value: the same object.
    fn to_value(&self) -> Value;
}

/// The public methods of a promise class.
pub const PROMISE_METHODS: &[&str] = &["__construct", "then", "getState", "wait"];

type Downcast = fn(&Object) -> Option<PromiseRef>;

static TYPES: Mutex<Vec<Downcast>> = Mutex::new(Vec::new());

fn downcast<T: Promise>(object: &Object) -> Option<PromiseRef> {
    let object: Object = Arc::clone(object);
    let any: Arc<dyn Any + Send + Sync> = object;
    any.downcast::<T>().ok().map(|p| p as PromiseRef)
}

/// Makes [`as_promise`] know a promise type of another crate.
pub fn register_promise_type<T: Promise>() {
    let Ok(mut types) = TYPES.lock() else {
        return;
    };
    let f: Downcast = downcast::<T>;
    if !types.iter().any(|g| ptr::fn_addr_eq(*g, f)) {
        types.push(f);
    }
}

/// `$value instanceof Promise`: the promise, for this crate's promises and
/// the registered types.
pub fn as_promise(value: &Value) -> Option<PromiseRef> {
    let Value::Object(object) = value else {
        return None;
    };
    if let Some(promise) =
        downcast::<FulfilledPromise>(object).or_else(|| downcast::<RejectedPromise>(object))
    {
        return Some(promise);
    }
    let types = TYPES
        .lock()
        .map_or_else(|_| Vec::new(), |types| types.clone());
    types.iter().find_map(|f| f(object))
}

/// `$value instanceof \Exception`: what `catch (\Exception $e)` catches
/// (not an `\Error`).
pub fn is_exception(value: &Value) -> bool {
    matches!(value, Value::Object(object)
        if object.class().trim_start_matches('\\').eq_ignore_ascii_case("Exception")
            || object.instance_of("Exception"))
}

/// A PHP `\TypeError`.
fn type_error(message: String) -> Thrown {
    Thrown::new("TypeError", message, 0)
}

/// The thrown object as the [`Thrown`] of a PHP method call, which keeps
/// the object ([`Thrown::from_object`]).
pub fn to_thrown(value: &Value) -> Thrown {
    let Value::Object(object) = value else {
        return type_error("Can only throw objects".to_owned());
    };
    Thrown::from_object(object.clone())
}

/// What a callable threw: the exception object, or one made from its class,
/// message and code when it was thrown without.
fn thrown_value(mut thrown: Thrown) -> Value {
    thrown
        .object
        .take()
        .map_or_else(|| Value::new_object(ThrownObject(thrown)), Value::Object)
}

/// A `?callable` argument: `null` is `None`; a closure or an object with
/// `__invoke()` is called with the value.
///
/// # Errors
///
/// A `\TypeError` for any other value.
pub fn callable(value: &Value, position: usize, method: &str) -> Result<Option<Callback>, Thrown> {
    match value {
        Value::Null => Ok(None),
        Value::Object(object) => {
            let object = Arc::clone(object);
            let any: Arc<dyn Any + Send + Sync> = Arc::clone(&object) as Arc<dyn Any + Send + Sync>;
            if let Ok(closure) = any.downcast::<Closure>() {
                return Ok(Some(callback(move |value| {
                    closure.call(&[value]).map_err(thrown_value)
                })));
            }
            if object
                .methods()
                .iter()
                .any(|m| m.eq_ignore_ascii_case("__invoke"))
            {
                return Ok(Some(callback(move |value| {
                    match object.call_method("__invoke", &[value]) {
                        Some(Ok(result)) => Ok(result),
                        Some(Err(thrown)) => Err(thrown_value(thrown)),
                        None => Ok(Value::Null),
                    }
                })));
            }
            Err(type_error(format!(
                "{method}(): Argument #{position} must be of type ?callable, {} given",
                value.debug_type()
            )))
        }
        other => Err(type_error(format!(
            "{method}(): Argument #{position} must be of type ?callable, {} given",
            other.debug_type()
        ))),
    }
}

/// An exception that a callable threw without its object: its class, message
/// and code.
#[derive(Debug)]
struct ThrownObject(Thrown);

impl PhpObject for ThrownObject {
    fn class(&self) -> &str {
        &self.0.class
    }

    fn properties(&self) -> php_value::PhpArray {
        php_value::PhpArray::new()
    }

    fn methods(&self) -> Vec<String> {
        vec!["getMessage".to_owned(), "getCode".to_owned()]
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        match name.to_ascii_lowercase().as_str() {
            "getmessage" => Some(Ok(Value::String(self.0.message.clone()))),
            "getcode" => Some(Ok(Value::Int(self.0.code))),
            _ => None,
        }
    }
}

/// `$promise->$name(...$arguments)` for the methods of [`Promise`].
pub fn call_promise_method(
    promise: &dyn Promise,
    class: &str,
    name: &str,
    arguments: &[Value],
) -> Option<Result<Value, Thrown>> {
    let argument = |i: usize| arguments.get(i).cloned().unwrap_or(Value::Null);
    Some(match name.to_ascii_lowercase().as_str() {
        "then" => {
            let method = format!("{class}::then");
            (|| {
                let on_fulfilled = callable(&argument(0), 1, &method)?;
                let on_rejected = callable(&argument(1), 2, &method)?;
                promise
                    .then(on_fulfilled, on_rejected)
                    .map(|p| p.to_value())
                    .map_err(|e| to_thrown(&e))
            })()
        }
        "getstate" => Ok(Value::from(promise.get_state().as_str())),
        "wait" => {
            let unwrap = arguments.first().is_none_or(Value::is_truthy);
            promise.wait(unwrap).map_err(|e| to_thrown(&e))
        }
        _ => return None,
    })
}
