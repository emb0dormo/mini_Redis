# micro_redis

`micro_redis` is a small Redis-like server written in Rust. It listens on
`127.0.0.1` and accepts commands encoded with the RESP array/bulk-string format.
It is intended as a learning project, not as a production Redis replacement.

## Requirements

- Rust and Cargo (install them with [rustup](https://rustup.rs/)).
- [Docker Desktop](https://www.docker.com/products/docker-desktop/) running
  for the Docker client example, or a local `redis-cli` installation.

Check that Rust and Cargo are installed:

```sh
rustc --version
cargo --version
```

## Build and run

From the project directory, compile the server:

```sh
cargo build
```

Start it on the default port, `6379`:

```sh
cargo run
```

The server prints a message when it starts listening. Leave this terminal open
while using the server, and stop it with `Ctrl+C`.

To use a different port, pass `--port` after Cargo's `--` separator:

```sh
cargo run -- --port 6380
```

The server binds only to `127.0.0.1`, so it accepts connections from the local
machine and is not exposed on other network interfaces.

## Connect with Docker

Start Docker Desktop and keep `cargo run` running in the first terminal. In a
second terminal, run:
This one is recommended one.
```sh
docker run --rm -it redis:7.4 redis-cli -h host.docker.internal -p 6379  
```

Docker downloads the image on first use. This runs only `redis-cli` in the
container; it connects to your Rust server on the host. `host.docker.internal`
is provided by Docker Desktop. If you started the server on a different port,
replace `6379` with that port.

Alternatively, if you have
[`redis-cli` installed locally](https://redis.io/docs/latest/operate/oss_and_stack/install/install-stack/install-redis-cli/),
connect without Docker:

```sh
redis-cli -h 127.0.0.1 -p 6379
```

Then try:

```text
PING
SET greeting hello
GET greeting
EXISTS greeting missing
LPUSH tasks first second
RPUSH tasks third
BLPOP tasks 1
BRPOP tasks 1
```

Use `QUIT` to close the client. When using the local client with a custom port,
replace `6379` with that port.

### Select a database

To connect directly to database `5` with Docker, add `-n 5`:

```sh
docker run --rm -it redis:7.4 redis-cli -h host.docker.internal -p 6379 -n 5
```

Or, immediately after connecting, select it in the interactive client:

```text
SELECT 5
SET example value
GET example
```

Databases are numbered `0` through `15`; each new connection starts in
database `0` unless another is selected. `SELECT` is only allowed before
commands other than `PING` or `SELECT` on that connection.

## Supported commands

- `PING [message]` — returns `PONG` or the supplied message.
- `SELECT index` — selects one of 16 in-memory databases (`0` through `15`).
  Select a database before issuing other commands on that connection.
- `SET key value` and `GET key` — store and retrieve string values.
- `EXISTS key [key ...]` — returns the number of supplied keys that exist.
- `LPUSH key value [value ...]` and `RPUSH key value [value ...]` — add values
  to a list and return its new length.
- `BLPOP key [key ...] timeout` and `BRPOP key [key ...] timeout` — remove and
  return an item from the first non-empty list, or return a null result when the
  timeout expires. A timeout of `0` waits indefinitely.

Commands and their arguments are case-insensitive only for the command name;
keys and values are stored as provided. Each client connection starts on
database `0`.

## Run the tests

The integration tests connect to `127.0.0.1:6379`. Start the server in one
terminal:

```sh
cargo run
```

Then, in a second terminal, run:

```sh
cargo test
```

The integration tests currently return early when they cannot connect to the
server. Therefore, `cargo test` may report success without exercising those
tests if the server is not running on port `6379`.

## Current limitations

- Data is held in memory and is lost when the server stops.
- Only the commands listed above and their implemented RESP forms are
  supported.
- There is no authentication, persistence, or production-grade compatibility
  guarantee.
