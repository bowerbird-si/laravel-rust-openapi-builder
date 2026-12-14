//! Import Laravel routes and enrich one operation with derived schemas.

use laravel::Application;
use laravel_rust_openapi_builder::{
    HttpMethod, JsonSchema, OpenApiDocument, RequestBody, ResponseObject, laravel::RouteImportOptions,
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
