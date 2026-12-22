# laravel-rust-openapi-builder

<!-- kit:badges -->
[![CI](https://img.shields.io/github/actions/workflow/status/bowerbird-si/laravel-rust-openapi-builder/ci.yml?branch=main&style=flat&logo=githubactions&logoColor=white&label=CI)](https://github.com/bowerbird-si/laravel-rust-openapi-builder/actions/workflows/ci.yml) [![status: alpha](https://img.shields.io/badge/status-alpha-orange?style=flat)](#status-and-licence) [![crates.io](https://img.shields.io/crates/v/laravel-rust-openapi-builder?style=flat&logo=rust&label=crates.io)](https://crates.io/crates/laravel-rust-openapi-builder) [![docs.rs](https://img.shields.io/docsrs/laravel-rust-openapi-builder?style=flat&logo=docsdotrs&label=docs.rs)](https://docs.rs/laravel-rust-openapi-builder) [![MSRV 1.99](https://img.shields.io/badge/MSRV-1.99-blue?style=flat&logo=rust)](#compatibility) [![Licence: MIT](https://img.shields.io/badge/licence-MIT-blue?style=flat)](LICENSE) [![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-brightgreen?style=flat&logo=rust)](https://github.com/bowerbird-si/laravel-rust-openapi-builder/blob/main/crates/laravel-rust-openapi-builder/src/lib.rs) [![Discord](https://img.shields.io/badge/community-Discord-5865F2?style=flat&logo=discord)](https://bowerbird.si/community)
<!-- /kit:badges -->

OpenAPI 3.1 document builder with Draft 2020-12 JSON Schema derivation (`schemars` 1) and Laravel for Rust 0.5 route introspection (`RouteTable`) and serving.

## Quick start

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-openapi-builder = "0.3"
schemars = "1"
serde = { version = "1", features = ["derive"] }
```

> Note: `#[derive(JsonSchema)]` expands to `::schemars::...`, so add `schemars = "1"` as a direct dependency when using the derive macro in your own crate.

```rust
use laravel::Application;
use laravel_rust_openapi_builder::{
    HttpMethod, JsonSchema, OpenApiDocument, RequestBody, ResponseObject,
    laravel::RouteImportOptions,
};
use serde::Serialize;

#[derive(JsonSchema, Serialize)]
struct NewBook {
    title: String,
}

#[derive(JsonSchema, Serialize)]
struct Book {
    id: u64,
    title: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_routing(|routing, _| {
            routing.routes(|router| {
                router.get("/api/books/{id}", || async { "book" });
                router.post("/api/books", || async { "created" });
            });
        })
        .try_create()?;

    let mut doc = OpenApiDocument::new("Library", "1.0");
    let count = doc.import_laravel_routes(
        app.routes(),
        &RouteImportOptions::default()
            .with_prefix("/api")
            .with_default_tag("Books"),
    )?;
    let input = doc.register_schema::<NewBook>()?;
    let book = doc.register_schema::<Book>()?;
    let create = doc
        .operation_mut(HttpMethod::Post, "/api/books")
        .ok_or("missing imported POST operation")?;
    create.summary = Some("Add a book".into());
    create.request_body = Some(RequestBody::json_ref(input).required(true));
    create.responses.clear();
    create
        .responses
        .insert("201".into(), ResponseObject::json_ref("Created", book));

    let json = doc.to_json()?;
    println!(
        "OpenAPI 3.1.0 | {count} Laravel operations | {} schemas | {} JSON bytes",
        doc.components.schemas.len(),
        json.len()
    );
    Ok(())
}
```

See [`crates/laravel-rust-openapi-builder/examples/laravel_routes.rs`](https://github.com/bowerbird-si/laravel-rust-openapi-builder/blob/main/crates/laravel-rust-openapi-builder/examples/laravel_routes.rs) and the framework-free walkthrough in [`crates/laravel-rust-openapi-builder/examples/quickstart.rs`](https://github.com/bowerbird-si/laravel-rust-openapi-builder/blob/main/crates/laravel-rust-openapi-builder/examples/quickstart.rs); CI builds and runs both examples.

For framework-free usage without `laravel-rust` or `schemars`:

```toml
[dependencies]
laravel-rust-openapi-builder = { version = "0.3", default-features = false }
```

## Documentation

- [Getting Started](https://github.com/bowerbird-si/laravel-rust-openapi-builder/blob/main/docs/getting-started.md) — installation, Laravel route introspection, and schema derivation
- [Cookbook](https://github.com/bowerbird-si/laravel-rust-openapi-builder/blob/main/docs/cookbook.md) — serving `/openapi.json`, security schemes, preserving manual operations, and standalone usage
- [Troubleshooting](https://github.com/bowerbird-si/laravel-rust-openapi-builder/blob/main/docs/troubleshooting.md) — validation errors, fallback routes, and `HEAD` handling

## Compatibility

<!-- kit:compatibility -->
| Crate | Framework | Lowest supported | Latest tested | MSRV |
| --- | --- | --- | --- | --- |
| `laravel-rust-openapi-builder` | `laravel-rust` 0.5 | 0.5.0 | 0.5.0 | 1.99 |
<!-- /kit:compatibility -->

<!-- kit:counts -->
21 tests (counted by `kit readme`)
<!-- /kit:counts -->

<!-- kit:related -->
## Related packages

- [`laravel-go-openapi-builder`](https://github.com/bowerbird-si/laravel-go-openapi-builder): the Go version of this package.
<!-- /kit:related -->

## Contributing

Issues and pull requests are welcome, of any size: bug reports, failing test cases, docs fixes, new
features. Contributions written with AI coding agents are welcome too; please say what you checked. Run
`scripts/kit ci` before opening a pull request, and see [CONTRIBUTING.md](https://github.com/bowerbird-si/laravel-rust-openapi-builder/blob/main/CONTRIBUTING.md). If you aren't
sure, open an issue first.

## Credits

Built for Laravel for Rust with optional `schemars` JSON Schema derivation.

## Status and licence

Maintenance status: active. MIT licensed, see [LICENSE](LICENSE).

Community package, not affiliated with Laravel.
