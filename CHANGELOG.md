# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5).

### Migration from 0.3

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-openapi-builder = "0.3"
```

After:

```toml
[dependencies]
laravel-rust = "0.7"
laravel-rust-openapi-builder = "0.4"
```

## [0.3.0] - 2026-12-22

Requires `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Migration from 0.2

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-openapi-builder = "0.2"
```

After:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-openapi-builder = "0.3"
```

## [0.2.0] - 2026-12-17

Requires `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `laravel-rust` 0.4 (was 0.3).

### Migration from 0.1

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = "0.3"
laravel-rust-openapi-builder = "0.1"
```

After:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-openapi-builder = "0.2"
```


## [0.1.0] - 2026-12-14

### Added

- OpenAPI 3.1.0 document model (`OpenApiDocument`, `OpenApiInfo`, `Server`, `Tag`, `PathItem`, `Operation`, `Parameter`, `ParameterLocation`, `RequestBody`, `MediaTypeObject`, `ResponseObject`, `HeaderObject`, `Components`, `SecurityScheme`, `SchemaRef`, `HttpMethod`) with deterministic `BTreeMap` serialization and structural validation (`validate()`, `to_json()`, `to_json_pretty()`).
- Optional Draft 2020-12 JSON Schema derivation (`schemars` default feature) re-exporting `JsonSchema` with `register_schema`, `register_schema_named`, and `with_schema`, hoisting `$defs` into `components.schemas` and rewriting local `$ref` pointers with deterministic collision suffixes.
- Optional Laravel for Rust 0.3 integration (`laravel` default feature) providing `laravel::import_routes` / `OpenApiDocument::import_laravel_routes`, `laravel::RouteImportOptions`, `laravel::openapi_response`, `laravel::serve_openapi_json`, and `OPENAPI_JSON_CONTENT_TYPE`.
- Runnable `quickstart` (framework-free) and `laravel_routes` examples and integration tests covering OpenAPI validation, `schemars` derivation, and live Laravel HTTP serving.
