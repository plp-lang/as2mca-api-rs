# AGENTS.md

`as2mca-api` is an unofficial async Rust HTTP client for CFT Platform 2 MCA,
with Platform 1 emulation.

## Working on the library

Start with [docs/INDEX.md](docs/INDEX.md). Open only the files relevant to your
task. Before changing a command, read its protocol page and keep the request and
response models, client method, and documented Rust support status in sync.
Preserve public Rust APIs and documented XML compatibility unless the task calls
for a breaking change.

Follow the existing Rust style and reuse the crate's XML and error helpers.
For Rust changes, run `just fmt-fix`, `just check`, and `just lint-fix`. Run the
affected tests. Report which backends you verified and why any check couldn't run.

## API contract tests

Run each case through the public client against both in-process WireMock and a
locally deployed application server, with the same test and assertions. Keep
endpoint selection, authentication, and stubs in the test harness.

A third-party test server won't support new features until it is updated. It may
return errors or behave incorrectly. Report what happened and keep the same
assertions on both backends.

Match XML structure rather than raw text. Check envelopes, command and variant
names, attributes and elements, field types and optionality, and collection
shapes. Cover supported variants and applicable documented errors. Assert shape
and types only. Use server-returned values in follow-up requests and treat
WireMock payload values as examples.

Leave `AS2MCA_API_URL`, `AS2MCA_API_USERNAME`, and `AS2MCA_API_PASSWORD` unset for
WireMock. Set all three for the local backend, using the application's base URL
and nonempty credentials. Keep credentials out of source, fixtures, and logs.
