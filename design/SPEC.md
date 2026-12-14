# Specification: `laravel-rust-openapi-builder`

## Purpose

`laravel-rust-openapi-builder` builds and validates OpenAPI 3.1.0 documents in Rust with optional Draft 2020-12 JSON Schema derivation (`schemars` 1) and Laravel for Rust 0.3 `RouteTable` introspection and JSON serving.

## Scope for v0.1.0

1. **Framework-free OpenAPI 3.1.0 document model and validator**
   - `OpenApiDocument` serializes deterministic OpenAPI 3.1.0 JSON (`BTreeMap` ordering) with `OpenApiInfo`, `Server`, `Tag`, `PathItem`, `Operation`, `Parameter` (`Path`, `Query`, `Header`, `Cookie`), `RequestBody`, `MediaTypeObject`, `ResponseObject`, `HeaderObject`, `Components`, `SecurityScheme`, and `SchemaRef`.
   - `OpenApiDocument::validate(&self)` checks non-empty `info.title`/`info.version`, valid path syntax and balanced non-empty `{param}` templates, exact path-parameter matching with `required == true`, non-empty valid response status codes, globally unique `operationId`s, local `#/components/schemas/...` `$ref` resolution, and security scheme resolution.
   - `to_json()` and `to_json_pretty()` validate before serializing.

2. **Draft 2020-12 JSON Schema derivation (default `schemars` feature)**
   - Re-exports `schemars::JsonSchema`.
   - `OpenApiDocument::register_schema::<T>()`, `register_schema_named::<T>(name)`, and `with_schema::<T>()` generate Draft 2020-12 schemas, strip `$schema`, hoist nested `$defs` into `components.schemas`, rewrite local `#/$defs/...` references to `#/components/schemas/...`, and allocate deterministic numeric suffixes on component-name collisions.

3. **Laravel for Rust 0.3 route introspection and serving (default `laravel` feature)**
   - `laravel::import_routes` / `OpenApiDocument::import_laravel_routes` inspects `laravel::routing::RouteTable` with `RouteImportOptions` (prefix filtering, excluded prefixes, optional `HEAD` inclusion, default tag, and preserve-vs-overwrite existing operations).
   - Expands trailing optional Laravel path parameters (`{slug?}`) into separate OpenAPI paths, attaches required string `path` parameters and unique `operationId`s, skips catch-all/fallback routes (including Laravel 0.3's `GET` + `HEAD` `/{fallback}` representation), and validates before committing changes to the document.
   - `laravel::openapi_response` and `laravel::serve_openapi_json` validate and pre-render compact JSON once, serving `application/openapi+json; charset=utf-8` (`OPENAPI_JSON_CONTENT_TYPE`) with `Cache-Control: public, max-age=300`.
   - Both `laravel` and `schemars` are independently toggleable via Cargo features.

## Explicit Non-Goals for v0.1.0

- Embedded Swagger UI / Redoc HTML asset bundling (serve the `/openapi.json` document to your preferred viewer).
- YAML serialization (JSON is native OpenAPI 3.1.0 and avoids extra parser dependencies).
- Automatic request/response body type extraction from arbitrary Axum/Laravel handler closures (callers enrich imported operations with derived schemas via `operation_mut`).
