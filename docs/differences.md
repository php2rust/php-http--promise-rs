# Differences from PHP

This is the list of the known differences between `php2rs-php-http-promise` and `php-http/promise` 1.3.1.
Each one has its reason, and the test that fixes the behaviour of the port.
"Types" in the last column means that the compiler enforces it.

Review: the list was made from the source, the notes and the tests of the port on
2026-12-26. It waits for the approval of the owner.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | A callback throws an exception. | It returns `Err` with the exception object. `then()` returns `Err` for what upstream does not catch (an `\Error`). | Rust has no exceptions. | `fulfilled_promise_spec.rs`, `rejected_promise_spec.rs` |
| 2 | Each caller gets the thrown exception object itself. | A call through `call_method()` (from another promise library) gives a `Thrown` with the class, the message, the code and the previous exception only. A direct Rust call gives the object itself. | `call_method()` of all PHP objects returns `Thrown`. | Types |
| 3 | `instanceof Promise` works for each class. | `as_promise()` does this. Another crate registers its promise type with `register_promise_type()`. | Rust has no `instanceof` for traits. | php-http--httplug-rs, `http_fulfilled_promise_spec.rs` |
