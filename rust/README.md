# Rust Port Scaffold

This directory is a Rust-first scaffold for porting the current TypeScript CLI.

## Goals

- Mirror the current TypeScript boundaries: CLI, router, local handler, cloud handler, config.
- Keep the first pass dependency-light so the project can compile and test cleanly before real HTTP/provider integrations are added.
- Make the pure routing behavior testable independently from Ollama or cloud APIs.

## Suggested Porting Order

1. `config.rs`
   Centralize defaults and environment loading.
2. `router.rs`
   Keep prompt construction and route parsing pure and well tested.
3. `local.rs`
   Add an Ollama HTTP client behind a trait.
4. `cloud.rs`
   Replace provider-name guessing with explicit provider config.
5. `cli.rs`
   Swap the simple parser for `clap` once the runtime behavior stabilizes.

## Current Status

- `cargo test` should pass without external dependencies.
- External API calls are intentionally stubbed behind clear result types.
- The crate is ready for incremental replacement of stubs with real integrations.
