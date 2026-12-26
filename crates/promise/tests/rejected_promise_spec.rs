//! The examples of RejectedPromiseSpec.php at php-http/promise
//! fc85b1fba37c169a69a07ef0d5a8075770cc1f83. `let()` constructs the
//! promise with `new \Exception()`; `beConstructedWith($exception)` in an
//! example constructs it with that one. `shouldHaveType()` checks the
//! class and `instanceof`; `Argument::is($a)->scoreArgument($b)` is `===`.
//!
//! Upstream: php-http/promise spec/RejectedPromiseSpec.php

#![expect(
    clippy::disallowed_types,
    reason = "test code: a promise handle is an Arc"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpObject, Value};
use php2rs_php_http_promise::{
    FULFILLED, FulfilledPromise, PROMISE_INTERFACE, Promise, REJECTED, RejectedPromise, callback,
};

use crate::support::{exception, same};

fn subject() -> Arc<RejectedPromise> {
    RejectedPromise::new(exception())
}

#[test]
fn it_is_initializable() {
    assert!(subject().instance_of(RejectedPromise::CLASS));
}

#[test]
fn it_is_a_promise() {
    assert!(subject().instance_of(PROMISE_INTERFACE));
}

#[test]
fn it_returns_a_fulfilled_promise() {
    let exception = exception();
    let subject = RejectedPromise::new(exception);
    let promise = subject
        .then(None, Some(callback(|_| Ok(Value::from("result")))))
        .unwrap();

    assert!(promise.instance_of(PROMISE_INTERFACE));
    assert!(promise.instance_of(FulfilledPromise::CLASS));
    assert_eq!(FULFILLED, promise.get_state().as_str());
    assert_eq!(Value::from("result"), promise.wait(true).unwrap());
}

#[test]
fn it_returns_a_rejected_promise() {
    let exception = exception();
    let subject = RejectedPromise::new(exception.clone());
    let expected = exception.clone();
    let promise = subject
        .then(
            None,
            Some(callback(move |received| {
                if same(&received, &expected) {
                    return Err(expected.clone());
                }
                Ok(Value::Null)
            })),
        )
        .unwrap();

    assert!(promise.instance_of(PROMISE_INTERFACE));
    assert!(promise.instance_of(RejectedPromise::CLASS));
    assert_eq!(REJECTED, promise.get_state().as_str());
    assert!(same(&exception, &promise.wait(true).unwrap_err()));
}

#[test]
fn it_returns_itself_when_no_on_rejected_callback_is_passed() {
    let subject = subject();
    let promise = subject.then(None, None).unwrap();
    assert!(same(&subject.to_value(), &promise.to_value()));
}

#[test]
fn it_is_in_rejected_state() {
    assert_eq!(REJECTED, subject().get_state().as_str());
}

#[test]
fn it_returns_an_exception() {
    let exception = exception();
    let subject = RejectedPromise::new(exception.clone());
    assert!(same(&exception, &subject.wait(true).unwrap_err()));
}

#[test]
fn it_does_not_unwrap_a_value() {
    assert!(subject().wait(false).is_ok());
}
