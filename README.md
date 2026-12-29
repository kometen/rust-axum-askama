# rust-axum-askama

A minimal webserver using Axum routing, askama templating in Rust.

To run this example Rust must be installed.

```
git clone git@github.com:kometen/rust-axum-askama.git
cd rust-axum-askama
cargo run
```

Logs are printed to the console as JSON, one object per line. Each request gets an ID, which is logged as `request_id` and returned in the `x-request-id` response header. An `x-request-id` header sent by the client is reused. Default log-level is `info`. If different log-level is desired start with

```LOG_LEVEL=DEBUG cargo run```

