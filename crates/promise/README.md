<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-php-http-promise

An unofficial Rust port of
[php-http/promise](https://github.com/php-http/promise) 1.3.1: the promise
interface of HTTPlug, with its fulfilled and rejected promises.

[Documentation](https://docs.rs/php2rs-php-http-promise) ·
[Source](https://github.com/php2rust/php-http--promise-rs/tree/main/crates/promise) ·
[Original PHP package](https://github.com/php-http/promise)

```toml
[dependencies]
php2rs-php-http-promise = "0.1.0"
php2rs-compatibility-tools = "0.1.0"
```

```rust
use php2rs_compatibility_tools::value::Value;
use php2rs_php_http_promise::{FulfilledPromise, Promise, State, callback};

let promise = FulfilledPromise::new(Value::from(20));
let next = promise.then(
    Some(callback(|value| match value {
        Value::Int(number) => Ok(Value::from(number + 1)),
        other => Ok(other),
    })),
    None,
)?;
assert_eq!(next.get_state(), State::Fulfilled);
assert_eq!(next.wait(true)?, Value::from(21));
```

Not affiliated with or endorsed by the PHP HTTP Team. MIT, as the original:
see LICENSE and LICENSE-UPSTREAM for the licenses and copyright notices.

## Status

| Upstream | Rust | Specs |
|---|---|---|
| `Promise` | `promise.rs` | (interface) |
| `FulfilledPromise` | `fulfilled_promise.rs` | FulfilledPromiseSpec 8/8 |
| `RejectedPromise` | `rejected_promise.rs` | RejectedPromiseSpec 8/8 |

`parity/php-http/promise.tsv`: 16 spec examples, 16 ported. Upstream tests
with phpspec, so the parity manifest lists the `it_*` examples of `spec/`
(`oracle/manifest.php`), and each Rust test has the example's name.

## Rust shape

- Values and exceptions are PHP values (`Value` of php2rs-compatibility-tools). A callback is
  `Fn(Value) -> Result<Value, Value>`; `Err` is the thrown object.
- `then()` returns `Result`: it catches an `\Exception` (an object that is
  `instanceof \Exception`) and lets anything else (an `\Error`) through, as
  upstream does.
- A promise is a PHP object: `to_value()` gives the same instance, and
  `then` without a callback gives the same instance back. Called as PHP
  methods (`call_method`), `then()`, `getState()` and `wait()` take PHP
  callables (a `Closure` or an object with `__invoke()`), so Guzzle's
  `Create::promiseFor()` can use a promise as a thenable. An exception
  thrown out of such a call becomes a `Thrown` with its class, message and
  code only.
- `as_promise()` answers `instanceof Promise`; other crates register their
  promise types with `register_promise_type()`.
