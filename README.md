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


## Run as a service

Works on FreeBSD (rc.d) and Linux (systemd, or SysV init on Debian-style systems such as Devuan). Build on the server, or on the same operating system and architecture, and install as root

```
cargo build --release
sudo service/install.sh
```

The script detects the system, installs the program and the service, and prints the commands to start it and to follow the log. It does not start anything itself. To upgrade, run both commands again and restart the service.

To change the log-level

- FreeBSD: `sysrc rust_axum_askama_loglevel=DEBUG`
- systemd: `systemctl edit rust-axum-askama` and add `[Service]` and `Environment=LOG_LEVEL=DEBUG`
- SysV init: put `LOG_LEVEL=DEBUG` in `/etc/default/rust-axum-askama`

and restart the service.
