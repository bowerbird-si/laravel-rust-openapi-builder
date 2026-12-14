# Cookbook

## Serve `/openapi.json` on a Laravel Router

`serve_openapi_json` validates and serializes the document once at startup and serves `application/openapi+json; charset=utf-8` with `Cache-Control: public, max-age=300`:

```rust
use laravel::routing::Router;
use laravel_rust_openapi_builder::{
    HttpMethod, OpenApiDocument, OpenApiError, laravel::serve_openapi_json,
};

fn mount_spec(router: &mut Router) -> Result<(), OpenApiError> {
    let doc = OpenApiDocument::new("Library", "1.0")
        .route(HttpMethod::Get, "/api/books/{id}", "Books", "Find a book");
    serve_openapi_json(router, "/openapi.json", &doc)
}
```

## Configure Bearer JWT Security and Servers

Attach `Server`, `Tag`, `SecurityScheme`, and `default_security` entries to the document; `validate()` checks that every referenced scheme exists in `components.securitySchemes`:

```rust
use laravel_rust_openapi_builder::{
    HttpMethod, OpenApiDocument, OpenApiError, SecurityScheme, Server, Tag,
};

fn build_authenticated_spec() -> Result<String, OpenApiError> {
    let doc = OpenApiDocument::new("Library", "1.0")
        .summary("Authenticated catalog API")
        .server(Server::new("https://api.example.com"))
        .tag(Tag::new("Books"))
        .security_scheme("bearerAuth", SecurityScheme::bearer_jwt())
        .default_security("bearerAuth", [])
        .route(HttpMethod::Get, "/books/{id}", "Books", "Find a book");

    doc.to_json()
}
```

## Preserve Manually Authored Operations When Importing Routes

`RouteImportOptions` leaves `overwrite_existing` disabled (`false`) by default. Define detailed operations before calling `import_laravel_routes` to keep your custom summaries, parameters, and schemas while automatically discovering all remaining routes:

```rust
use laravel::routing::RouteTable;
use laravel_rust_openapi_builder::{
    HttpMethod, OpenApiDocument, OpenApiError, laravel::RouteImportOptions,
};

fn import_preserving_custom(routes: &RouteTable) -> Result<OpenApiDocument, OpenApiError> {
    let mut doc = OpenApiDocument::new("Library", "1.0")
        .route(HttpMethod::Get, "/api/books", "Books", "Custom list summary");

    doc.import_laravel_routes(
        routes,
        &RouteImportOptions::default()
            .with_prefix("/api")
            .exclude_prefix("/api/internal")
            .with_default_tag("API"),
    )?;

    Ok(doc)
}
```

## Standalone Usage Without Laravel

With `--no-default-features`, build and validate OpenAPI 3.1.0 documents using only `serde`, `serde_json`, and `thiserror`:

```rust
use laravel_rust_openapi_builder::{
    HttpMethod, OpenApiDocument, OpenApiError, Operation, ResponseObject,
};
use serde_json::json;

fn standalone_spec() -> Result<String, OpenApiError> {
    let doc = OpenApiDocument::new("Library", "1.0")
        .schema(
            "Book",
            json!({"type": "object", "properties": {"title": {"type": "string"}}}),
        )
        .operation(
            HttpMethod::Get,
            "/books",
            Operation::new()
                .tag("Books")
                .summary("List books")
                .response("200", ResponseObject::json_ref("OK", "Book")),
        );

    doc.to_json()
}
```
