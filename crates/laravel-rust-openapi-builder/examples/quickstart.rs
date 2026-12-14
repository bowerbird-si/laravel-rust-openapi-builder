//! Build and validate an OpenAPI document without a framework.

use laravel_rust_openapi_builder::{
    HttpMethod, OpenApiDocument, OpenApiError, Operation, ResponseObject, Server, Tag,
};
use serde_json::json;

fn main() -> Result<(), OpenApiError> {
    let doc = OpenApiDocument::new("Library", "1.0")
        .server(Server::new("https://example.com"))
        .tag(Tag::new("Books"))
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
        )
        .route(HttpMethod::Get, "/books/{id}", "Books", "Find a book");

    let json = doc.to_json()?;
    println!(
        "OpenAPI 3.1.0 | {} | {} paths | {} JSON bytes",
        doc.info.title,
        doc.paths.len(),
        json.len()
    );
    Ok(())
}
