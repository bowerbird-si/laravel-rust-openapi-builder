//! Exercise Laravel 0.5 route discovery and the published HTTP response.

#![cfg(feature = "laravel")]

use std::io;
use std::time::Duration;

use laravel::Application;
use laravel::http::{Method, header};
use laravel::routing::Router;
use laravel::testing::MakesHttpRequests;
use laravel_rust_openapi_builder::{
    HttpMethod, OpenApiDocument, OpenApiError, Operation, ResponseObject,
    laravel::{
        OPENAPI_JSON_CONTENT_TYPE, RouteImportOptions, import_routes, openapi_response, serve_openapi_json,
    },
};
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{sleep, timeout};

fn app() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_routing(|routing, _| {
            routing.routes(|router| {
                router.get("api/users/{id}", || async { "show" });
                router.post("/api/users", || async { "create" });
                router.get("/api/archive/{year?}/{month?}", || async { "archive" });
                router.get("/api/book-{book:slug}", || async { "book" });
                router.get("/api/{{draft}}", || async { "draft" });
                router.get("/api/café", || async { "cafe" });
                router.get("/api/internal", || async { "internal" });
                router.get("/api/private/tools", || async { "private" });
                router.get("/apiary", || async { "outside the API prefix" });
                router.get("/openapi.json", || async { "existing docs route" });
                router.any("/api/any", || async { "any" });
                router.on(&[Method::HEAD], "/api/probe", || async { "head" });
                router.on(&[Method::TRACE], "/api/trace", || async { "trace" });
                router.get("/api/files/{*path}", || async { "catch-all" });
                router.prefix("/api").group(|router| {
                    router.fallback(|| async { "api fallback" });
                });
                router.fallback(|| async { "root fallback" });
            });
        })
        .create()
}

#[test]
fn imports_real_routes_without_overwriting_manual_operations() -> Result<(), OpenApiError> {
    let app = app();
    let mut doc = OpenApiDocument::new("Library", "1.0")
        .route(HttpMethod::Get, "/api/users/{id}", "Manual", "Find a user")
        .operation(
            HttpMethod::Get,
            "/custom",
            Operation::new()
                .operation_id("post_api_users")
                .response("200", ResponseObject::new("Manual")),
        );
    let options = RouteImportOptions::default()
        .with_prefix("api/")
        .exclude_prefix("/api/internal")
        .exclude_prefix("/api/private")
        .with_default_tag("API");
    assert_eq!(doc.import_laravel_routes(app.routes(), &options)?, 15);
    doc.validate()?;

    for skipped in [
        "/apiary",
        "/api/internal",
        "/api/private/tools",
        "/openapi.json",
        "/api/{fallback}",
        "/{fallback}",
        "/api/files/{*path}",
    ] {
        assert!(!doc.paths.contains_key(skipped), "{skipped}");
    }
    let users = &doc.paths["/api/users/{id}"].operations;
    assert!(!users.contains_key(&HttpMethod::Head));
    assert_eq!(users[&HttpMethod::Get].summary.as_deref(), Some("Find a user"));
    assert_eq!(users[&HttpMethod::Get].tags, ["Manual"]);
    let create = &doc.paths["/api/users"].operations[&HttpMethod::Post];
    assert_eq!(create.operation_id.as_deref(), Some("post_api_users_2"));
    assert_eq!(create.tags, ["API"]);
    assert_eq!(create.responses["200"].description, "OK");

    let optional = &doc.paths["/api/archive/{year}/{month}"].operations[&HttpMethod::Get];
    assert_eq!(
        optional
            .parameters
            .iter()
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>(),
        ["year", "month"]
    );
    assert!(optional.parameters.iter().all(|p| p.required));
    assert!(doc.paths.contains_key("/api/archive"));
    assert!(doc.paths.contains_key("/api/archive/{year}"));
    assert_eq!(
        doc.paths["/api/book-{book}"].operations[&HttpMethod::Get].parameters[0].name,
        "book"
    );
    assert!(doc.paths.contains_key("/api/%7Bdraft%7D"));
    assert!(doc.paths.contains_key("/api/caf%C3%A9"));
    assert!(doc.paths["/api/probe"].operations.contains_key(&HttpMethod::Head));
    assert!(
        doc.paths["/api/trace"]
            .operations
            .contains_key(&HttpMethod::Trace)
    );
    let any = &doc.paths["/api/any"].operations;
    assert_eq!(any.len(), 6);
    assert!(!any.contains_key(&HttpMethod::Trace));
    assert!(!any.contains_key(&HttpMethod::Head));
    assert_eq!(import_routes(&mut doc, app.routes(), &options)?, 0);
    Ok(())
}

#[test]
fn optionally_includes_head_and_replaces_manual_operations() -> Result<(), OpenApiError> {
    let app = app();
    let mut doc = OpenApiDocument::new("Library", "1.0").route(
        HttpMethod::Get,
        "/api/users/{id}",
        "Manual",
        "Find a user",
    );
    let options = RouteImportOptions::default()
        .with_prefix("/api/users")
        .include_head(true)
        .with_default_tag("Imported")
        .overwrite_existing(true);
    assert_eq!(import_routes(&mut doc, app.routes(), &options)?, 3);
    let users = &doc.paths["/api/users/{id}"].operations;
    assert!(users.contains_key(&HttpMethod::Head));
    assert_eq!(users[&HttpMethod::Get].tags, ["Imported"]);
    let parameter = &users[&HttpMethod::Get].parameters[0];
    assert_eq!(parameter.name, "id");
    assert!(parameter.required);
    doc.validate()
}

#[test]
fn validates_before_mutating_the_document_or_registering_a_route() {
    let app = app();
    let mut doc = OpenApiDocument::new("", "1.0");
    let mut router = Router::default();
    assert!(matches!(
        import_routes(&mut doc, app.routes(), &RouteImportOptions::default()),
        Err(OpenApiError::EmptyTitle)
    ));
    assert!(doc.paths.is_empty());
    assert!(matches!(openapi_response(&doc), Err(OpenApiError::EmptyTitle)));
    assert!(matches!(
        serve_openapi_json(&mut router, "/openapi.json", &doc),
        Err(OpenApiError::EmptyTitle)
    ));
}

fn serving_app() -> Result<Application, OpenApiError> {
    let doc =
        OpenApiDocument::new("Library", "1.0").route(HttpMethod::Get, "/books/{id}", "Books", "Find a book");
    let direct = openapi_response(&doc)?;
    assert_eq!(direct.headers()[header::CONTENT_TYPE], OPENAPI_JSON_CONTENT_TYPE);

    Ok(Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_routing(move |routing, _| {
            routing.routes(move |router| {
                assert!(serve_openapi_json(router, "/openapi.json", &doc).is_ok());
            });
        })
        .create())
}

#[tokio::test]
async fn serves_cached_json_through_laravel_requests() -> Result<(), OpenApiError> {
    let app = serving_app()?;
    let response = app.get("/openapi.json").await;
    response.assert_status(200);
    assert_eq!(response.header("content-type"), Some(OPENAPI_JSON_CONTENT_TYPE));
    assert_eq!(response.header("cache-control"), Some("public, max-age=300"));
    assert_eq!(response.json()["openapi"], "3.1.0");
    assert_eq!(
        response.json()["paths"]["/books/{id}"]["get"]["summary"],
        "Find a book"
    );
    Ok(())
}

#[tokio::test]
async fn serves_json_over_http() -> Result<(), Box<dyn std::error::Error>> {
    let app = serving_app()?;
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?;
    drop(listener);

    let request = async {
        let mut connection = loop {
            match TcpStream::connect(address).await {
                Ok(connection) => break connection,
                Err(error) if error.kind() == io::ErrorKind::ConnectionRefused => {
                    sleep(Duration::from_millis(10)).await
                }
                Err(error) => return Err(error),
            }
        };
        connection
            .write_all(b"GET /openapi.json HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await?;
        let mut response = String::new();
        connection.read_to_string(&mut response).await?;
        Ok::<_, io::Error>(response)
    };

    let response = tokio::select! {
        result = app.serve(address) => {
            result?;
            return Err(io::Error::other("server exited before replying").into());
        }
        result = timeout(Duration::from_secs(5), request) => result??,
    };
    let (headers, body) = response
        .split_once("\r\n\r\n")
        .ok_or("missing HTTP header separator")?;
    assert!(headers.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(
        headers
            .lines()
            .any(|line| line == format!("content-type: {OPENAPI_JSON_CONTENT_TYPE}"))
    );
    assert!(
        headers
            .lines()
            .any(|line| line == "cache-control: public, max-age=300")
    );
    let json: Value = serde_json::from_str(body)?;
    assert_eq!(json["openapi"], "3.1.0");
    assert_eq!(
        json["paths"]["/books/{id}"]["get"]["responses"]["200"]["description"],
        "OK"
    );
    Ok(())
}
