//! The examples of FulfilledPromiseSpec.php at php-http/promise
//! fc85b1fba37c169a69a07ef0d5a8075770cc1f83. `let()` constructs the
//! promise with `'result'`; `shouldHaveType()` checks the class and
//! `instanceof`.
//!
//! Upstream: php-http/promise spec/FulfilledPromiseSpec.php

#![expect(
    clippy::disallowed_types,
    reason = "test code: a promise handle is an Arc"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::object::Closure;
use php2rs_compatibility_tools::value::{PhpObject, Thrown, Value};
use php2rs_php_http_promise::{
    FULFILLED, FulfilledPromise, PROMISE_INTERFACE, Promise, REJECTED, RejectedPromise, callback,
};

use crate::support::{exception, same};

fn subject() -> Arc<FulfilledPromise> {
    FulfilledPromise::new(Value::from("result"))
}

#[test]
fn it_is_initializable() {
    assert!(subject().instance_of(FulfilledPromise::CLASS));
}

#[test]
fn it_is_a_promise() {
    assert!(subject().instance_of(PROMISE_INTERFACE));
}

#[test]
fn it_returns_a_fulfilled_promise() {
    let promise = subject().then(Some(callback(Ok)), None).unwrap();

    assert!(promise.instance_of(PROMISE_INTERFACE));
    assert!(promise.instance_of(FulfilledPromise::CLASS));
    assert_eq!(FULFILLED, promise.get_state().as_str());
    assert_eq!(Value::from("result"), promise.wait(true).unwrap());
}

#[test]
fn it_returns_a_rejected_promise() {
    let exception = exception();
    let thrown = exception.clone();
    let promise = subject()
        .then(Some(callback(move |_| Err(thrown.clone()))), None)
        .unwrap();

    assert!(promise.instance_of(PROMISE_INTERFACE));
    assert!(promise.instance_of(RejectedPromise::CLASS));
    assert_eq!(REJECTED, promise.get_state().as_str());
    assert!(same(&exception, &promise.wait(true).unwrap_err()));
}

#[test]
fn it_returns_itself_when_no_on_fulfilled_callback_is_passed() {
    let subject = subject();
    let promise = subject.then(None, None).unwrap();
    assert!(same(&subject.to_value(), &promise.to_value()));
}

#[test]
fn it_is_in_fulfilled_state() {
    assert_eq!(FULFILLED, subject().get_state().as_str());
}

#[test]
fn it_has_a_result() {
    assert_eq!(Value::from("result"), subject().wait(true).unwrap());
}

#[test]
fn it_does_not_unwrap_a_value() {
    assert_ne!(Value::from("result"), subject().wait(false).unwrap());
}

/// A PHP closure given to `then()` that throws: the rejected promise and
/// what `wait()` throws have the same exception.
#[test]
fn a_php_closure_that_throws_rejects_with_its_exception() {
    let exception = exception();
    let Value::Object(object) = exception.clone() else {
        panic!("an exception is an object");
    };
    let rejecter = Closure::throwing_object(move |_| Err(Thrown::from_object(object.clone())));

    let promise = subject().call_method("then", &[rejecter]).unwrap().unwrap();
    let Value::Object(promise) = promise else {
        panic!("then() returns a promise");
    };

    assert!(promise.instance_of(PROMISE_INTERFACE));
    let thrown = promise.call_method("wait", &[]).unwrap().unwrap_err();
    assert_eq!("Exception", thrown.class);
    assert!(same(&exception, &Value::Object(thrown.object.unwrap())));
}

/// An `\Error` is not caught by `then()`; thrown without an object, it keeps
/// its class, message and code.
#[test]
fn a_php_closure_that_throws_without_an_object() {
    let rejecter = Closure::throwing_object(|_| Err(Thrown::new("Error", "For test.", 3)));

    let thrown = subject()
        .call_method("then", &[rejecter])
        .unwrap()
        .unwrap_err();

    assert_eq!("Error", thrown.class);
    assert_eq!(b"For test.", thrown.message.as_bytes());
    assert_eq!(3, thrown.code);
}
