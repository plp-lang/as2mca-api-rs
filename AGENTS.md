# AGENTS.md

## Project overview

`as2mca-api` is an unofficial asynchronous Rust HTTP client for the CFT banking
system's Platform 2 MCA application server, including Platform 1 emulation.
It uses `serde` and `quick-xml` for typed XML requests and responses. The client
covers authentication and sessions, system and user metadata, classes and
types, views, operations, and object locks. See [README.md](README.md) for
usage examples and the server versions tested with this library.

## Repository layout

| Path | Contents |
| --- | --- |
| [`src/lib.rs`](src/lib.rs), [`src/client.rs`](src/client.rs) | Public module exports and the async HTTP client, including authentication and session handling. |
| [`src/requests.rs`](src/requests.rs), [`src/requests/`](src/requests/) | XML request wrappers, shared model definitions, and borrowed and owned request types. |
| [`src/responses.rs`](src/responses.rs), [`src/serde_helpers.rs`](src/serde_helpers.rs), [`src/error.rs`](src/error.rs) | XML response models, custom Serde adapters, and client errors. |
| [`docs/protocol.md`](docs/protocol.md), [`docs/protocol/`](docs/protocol/) | XML protocol reference and command index. The command group pages describe request and response shapes, field types, and Rust implementation status (implemented, partial, or unimplemented). |
| [`tests/`](tests/), [`tests/common/`](tests/common/) | Integration and serialization tests, shared fixtures, and backend setup. |
| [`examples/`](examples/) | Runnable examples for reading view data and invoking an operation. |
| [`Cargo.toml`](Cargo.toml), [`justfile`](justfile) | Crate metadata, dependencies, lint configuration, and development commands. |

## Development workflow

- Read the relevant protocol page before changing a command. Keep the request
  model, response model, client method, and documented support status in sync
  with the change. Preserve public Rust APIs and documented XML compatibility
  unless the task calls for a breaking change.
- Follow the existing Rust style and reuse the crate's XML and error-handling
  helpers. Use `just fmt-fix`, `just check`, and `just lint-fix` for Rust changes.
- Run the affected tests and report which backends were verified. If a check
  could not run, state why.

## API testing requirements

- Run every API contract case against both an in-process `wiremock` server and
  a locally deployed application server. Share the test and its assertions
  across both backends. Put endpoint selection, authentication setup, and
  WireMock stubs in the test harness. Do not branch, weaken, or skip contract
  assertions based on the backend.
- Exercise the public client. Check the documented XML request and response
  envelopes, command and variant names, attributes and elements, required and
  optional fields, collection shapes, and field types. Cover supported protocol
  variants, including documented error shapes where applicable. Match XML
  structure rather than raw XML text.
- Assert API shape and types only. Do not assert exact payload values such as
  session IDs, version numbers, row counts, localized messages, or business
  data. Use values returned by the server as inputs to follow-up requests when
  needed. WireMock fixtures supply representative data; their literal values
  are not expected live-server results.
- For the shared backend selector, leave `AS2MCA_API_URL`,
  `AS2MCA_API_USERNAME`, and `AS2MCA_API_PASSWORD` unset for WireMock. Set all
  three to nonempty values for the local server; the URL is the application's
  base URL. Keep credentials out of source, fixtures, and logs.
