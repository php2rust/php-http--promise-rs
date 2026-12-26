//! Test support: `new \Exception()` as a PHP value, and `===` on objects.
//!
//! Upstream: none

use std::ptr;

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Value};

/// A PHP `\Exception`.
#[derive(Debug)]
pub struct TestException;

impl PhpObject for TestException {
    fn class(&self) -> &'static str {
        "Exception"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        matches!(class.trim_start_matches('\\'), "Exception" | "Throwable")
    }
}

/// `new \Exception()`.
pub fn exception() -> Value {
    Value::new_object(TestException)
}

/// `$a === $b` for objects.
pub fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Object(a), Value::Object(b)) => ptr::addr_eq(&raw const **a, &raw const **b),
        _ => false,
    }
}
