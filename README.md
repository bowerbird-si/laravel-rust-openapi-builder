# laravel-rust-openapi-builder

<!-- kit:badges -->
[![CI](https://img.shields.io/github/actions/workflow/status/bowerbird-si/laravel-rust-openapi-builder/ci.yml?branch=main&style=flat&logo=githubactions&logoColor=white&label=CI)](https://github.com/bowerbird-si/laravel-rust-openapi-builder/actions/workflows/ci.yml) [![status: pre-release](https://img.shields.io/badge/status-pre--release-orange?style=flat)](#status-and-licence) [![docs](https://img.shields.io/badge/docs-guide-blue?style=flat&logo=readthedocs)](https://github.com/bowerbird-si/laravel-rust-openapi-builder/blob/main/docs/index.md) [![MSRV 1.99](https://img.shields.io/badge/MSRV-1.99-blue?style=flat&logo=rust)](#compatibility) [![Licence: MIT](https://img.shields.io/badge/licence-MIT-blue?style=flat)](LICENSE) [![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-brightgreen?style=flat&logo=rust)](https://github.com/bowerbird-si/laravel-rust-openapi-builder/blob/main/crates/laravel-rust-openapi-builder/src/lib.rs)
<!-- /kit:badges -->

OpenAPI 3.1 document builder with JSON Schema derivation and Laravel for Rust route introspection.

**Status:** in development, not released yet.

## Quick start

```toml
[dependencies]
laravel-rust-openapi-builder = { git = "https://github.com/bowerbird-si/laravel-rust-openapi-builder" }
```

```rust
//! Quick start: the README shows this program, and CI builds and runs it.

fn main() {
    println!("laravel-rust-openapi-builder {}", laravel_rust_openapi_builder::version());
}
```

The same program is [`crates/laravel-rust-openapi-builder/examples/quickstart.rs`](https://github.com/bowerbird-si/laravel-rust-openapi-builder/blob/main/crates/laravel-rust-openapi-builder/examples/quickstart.rs);
CI builds and runs it.

## Installation and configuration

See the [guide](https://github.com/bowerbird-si/laravel-rust-openapi-builder/blob/main/docs/index.md).

## Compatibility

<!-- kit:compatibility -->
| Crate | Framework | Lowest supported | Latest tested | MSRV |
| --- | --- | --- | --- | --- |
| `laravel-rust-openapi-builder` | none | — | — | 1.99 |
<!-- /kit:compatibility -->

<!-- kit:counts -->
1 tests (counted by `kit readme`)
<!-- /kit:counts -->

<!-- kit:related -->
<!-- /kit:related -->

## Contributing

Issues and pull requests are welcome, of any size: bug reports, failing test cases, docs fixes, new
features. Contributions written with AI coding agents are welcome too; please say what you checked. Run
`scripts/kit ci` before opening a pull request, and see [CONTRIBUTING.md](CONTRIBUTING.md). If you aren't
sure, open an issue first.

## Credits

Built for Laravel for Rust.

## Status and licence

Maintenance status: active. MIT licensed, see [LICENSE](LICENSE).

Community package, not affiliated with Laravel.
