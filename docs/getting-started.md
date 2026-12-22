# Getting Started

## Requirements

- Rust **1.99** or newer (edition 2024)
- Laravel for Rust **0.5** (enabled by default via the `laravel` feature; disable with `default-features = false` for standalone use)

## Installation

The Laravel route example below assumes an existing Laravel for Rust 0.5 application with `laravel-rust`, `serde` (`derive`), and `schemars = "1"` (required directly whenever you use `#[derive(JsonSchema)]`). Add `laravel-rust-openapi-builder` alongside them:

```bash
cargo add laravel-rust-openapi-builder
```

For framework-free usage without `laravel-rust` or `schemars`:

```bash
cargo add laravel-rust-openapi-builder --no-default-features
```

For framework-free usage with `schemars` derivation enabled:

```bash
cargo add laravel-rust-openapi-builder --no-default-features --features schemars
```

## Introspect Laravel Routes and Derive Schemas

Build your Laravel application, import its `RouteTable` into an `OpenApiDocument`, register `#[derive(JsonSchema)]` types, and enrich specific operations with typed request bodies and responses:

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

fn build_spec(app: &Application) -> Result<String, Box<dyn std::error::Error>> {
    let mut doc = OpenApiDocument::new("Library", "1.0");
    doc.import_laravel_routes(
        app.routes(),
        &RouteImportOptions::default()
            .with_prefix("/api")
            .with_default_tag("Books"),
    )?;

    let input = doc.register_schema::<NewBook>()?;
    let book = doc.register_schema::<Book>()?;

    if let Some(create) = doc.operation_mut(HttpMethod::Post, "/api/books") {
        create.summary = Some("Add a book".into());
        create.request_body = Some(RequestBody::json_ref(input).required(true));
        create.responses.clear();
        create
            .responses
            .insert("201".into(), ResponseObject::json_ref("Created", book));
    }

    Ok(doc.to_json_pretty()?)
}
```

## Next Steps

- Serve the validated spec on `/openapi.json` and configure security schemes in the [Cookbook](cookbook.md).
- Check common validation errors and Laravel route notes in [Troubleshooting](troubleshooting.md).
