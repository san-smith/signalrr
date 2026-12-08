# Changelog

All notable changes to this crate. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow
[Semantic Versioning](https://semver.org/).

## [0.1.0-alpha.4] - 2026-12-08

### Changed

- A failed WebSocket connect and a WebSocket read error log at `warn`, not `error`: both
  reach the caller as an error or a closed connection, and its reconnect policy decides
  whether that is a failure. Forwarded to an error tracker, every dropped connection
  became an incident.

## [0.1.0-alpha.3] - 2026-12-04

### Added

- The custom `messagepack+zstd` hub protocol (feature `messagepack-zstd`):
  `MessagePackZstdProtocol`, `ZstdDecoder`, `DefaultZstdDecoder` and
  `HubConnectionBuilder::with_messagepack_zstd_protocol`. Same frames as
  `messagepack+brotli`, payloads compressed with Zstandard; decoded by the pure Rust `ruzstd`,
  so the Windows target still checks without a C toolchain.
- The fake hub of `test-support` speaks `messagepack+zstd`.
- The `record` example takes `SIGNALR_PROTOCOL=messagepack+zstd` and writes its decompressed
  payloads.

### Changed

- The error for text input to `messagepack+brotli` names the protocol as negotiated
  (`messagepack+brotli`).

## [0.1.0-alpha.2] - 2026-10-31

### Changed

- Dependencies updated: `thiserror` 2, `tokio-tungstenite` 0.30, `reqwest` 0.13, `brotli` 9,
  `tokio` 1.54. `reqwest` goes without default features and keeps `native-tls`, so the
  Windows target still checks on Linux and macOS without a C toolchain.
- Public types of these crates change with them: `with_http_client` takes a `reqwest` 0.13
  `Client`, `Error::Http` and `Error::WebSocket` wrap the errors of `reqwest` 0.13 and
  `tungstenite` 0.30.

### Fixed

- Tests no longer call `UnboundedReceiver::try_next`, deprecated in newer `futures-channel`
  (0.3.34): CI failed on it under `-D warnings`.

## [0.1.0-alpha] - 2026-10-31

First tagged release. Not published on crates.io yet: depend on the git tag. The API is not
stable.

### Added

- HTTP negotiate with redirects and `connectionToken`; one retry on `401` with a fresh access
  token.
- WebSocket transport with an ordered send queue; TLS through `native-tls`.
- JSON and MessagePack v2 hub protocols, the custom `messagepack+brotli` protocol (feature
  `messagepack-brotli`).
- `invoke`, `send`, `on`, `on_async`, `off`; typed handlers `on_typed` that deserialize
  straight from the received MessagePack bytes.
- Streaming both ways: `stream()` and client-to-server stream arguments.
- Automatic reconnect with a `RetryPolicy`, stateful reconnect with `Ack` and `Sequence`
  that resumes the same connection over a new WebSocket.
- Keep-alive ping and server timeout, lifecycle callbacks, handshake version selection.
- In-process fake hub for tests of code built on this client (feature `test-support`).
- Example that records raw hub frames.

### Fixed

- The access token is put into the WebSocket URL once and kept out of logged URLs.
- The WebSocket opens at the URL negotiate redirected to.
- The ping timer counts from sent messages, the server timeout from received ones.
- `close()` aborts a `start()` that waits for the server.

[0.1.0-alpha.4]: https://github.com/san-smith/signalrr/releases/tag/v0.1.0-alpha.4
[0.1.0-alpha.3]: https://github.com/san-smith/signalrr/releases/tag/v0.1.0-alpha.3
[0.1.0-alpha.2]: https://github.com/san-smith/signalrr/releases/tag/v0.1.0-alpha.2
[0.1.0-alpha]: https://github.com/san-smith/signalrr/releases/tag/v0.1.0-alpha
