# `laravel-rust-openapi-builder`

OpenAPI 3.1 document builder with JSON Schema derivation and Laravel for Rust route introspection.

Community package, not affiliated with Laravel.

> **Community package.** Not affiliated with or endorsed by Laravel.

## What It Provides

- **Validated OpenAPI 3.1.0 builder (`OpenApiDocument`)**: deterministic JSON output (`BTreeMap` ordering) with typed `Operation`, `Parameter`, `RequestBody`, `ResponseObject`, `SecurityScheme`, and `Components` models plus structural validation (`validate()`, `to_json()`, `to_json_pretty()`).
- **Draft 2020-12 JSON Schema derivation (`schemars` feature, enabled by default)**: derive `JsonSchema` on Rust structs and enums, register them with `register_schema::<T>()`, automatically hoist `$defs` into `components.schemas`, and rewrite `#/$defs/...` references to `#/components/schemas/...`.
- **Laravel for Rust 0.5 route introspection & serving (`laravel` feature, enabled by default)**: import routes directly from `app.routes()` with prefix/exclusion filters, preserve manually enriched operations, and serve validated pre-rendered JSON at `/openapi.json` (`application/openapi+json; charset=utf-8`).
- **Composable feature flags**: disable either or both default features (`default-features = false`) for framework-free or schema-free usage.

## Documentation

- [Getting Started](getting-started.md) — installation, Laravel route introspection, and schema derivation
- [Cookbook](cookbook.md) — serving `/openapi.json`, security schemes, manual operations, and standalone usage
- [Troubleshooting](troubleshooting.md) — validation errors, fallback routes, and feature flag combinations
