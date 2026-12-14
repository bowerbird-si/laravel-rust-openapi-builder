# 0001: OpenAPI 3.1.0 with `schemars` 1 Draft 2020-12 Derivation and `RouteTable` Introspection

- **Status:** Accepted
- **Date:** 2026-12-14

## Context

Laravel for Rust 0.3 exposes a runtime `RouteTable` (`Application::routes()`) listing every registered route's HTTP methods, URI template, domain, handler, and middleware. Meanwhile, OpenAPI 3.1.0 natively adopts JSON Schema Draft 2020-12.

## Decision

1. **Target OpenAPI 3.1.0 directly with deterministic `BTreeMap` serialization** and run structural validation (`validate()`) inside `to_json()` and `to_json_pretty()` so broken path templates, dangling `$ref` pointers, or duplicate `operationId`s fail early.
2. **Derive component schemas via `schemars` 1 (`Draft 2020-12`) behind the default `schemars` feature**, hoisting `$defs` into `components.schemas` and rewriting local references to `#/components/schemas/...` with deterministic suffixing on collisions.
3. **Import routes from `laravel::routing::RouteTable` behind the default `laravel` feature**, preserving manually authored operations by default (`overwrite_existing = false`) so applications can combine automatic route discovery with hand-enriched request/response schemas.
4. **Skip Laravel 0.3 fallback routes (`GET` + `HEAD` ending in `/{fallback}`)** and document that ordinary routes with identical metadata are also skipped because Laravel 0.3 does not distinguish them in `RouteInfo`.

## Consequences

- Zero-dependency-overhead standalone usage works with `default-features = false` (`serde`, `serde_json`, `thiserror` only).
- Full Laravel 0.3 apps get automatic route discovery, derived JSON Schemas, validation, and pre-rendered `/openapi.json` serving with zero unsafe code and zero `cargo deny` advisories.
