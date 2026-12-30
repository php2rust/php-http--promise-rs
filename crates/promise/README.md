<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php-http/promise

A port of `php-http/promise` 1.3.1 (`fc85b1fb`),
the promise interface of HTTPlug, which symfony/http-client's
`HttplugClient` uses. MIT; php-http/promise copyright PHP HTTP Team.
Unofficial.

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

- Values and exceptions are PHP values (`php_value::Value`). A callback is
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
