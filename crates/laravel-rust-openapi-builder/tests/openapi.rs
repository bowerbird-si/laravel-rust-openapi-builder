//! Exercise framework-free document building and validation.

use laravel_rust_openapi_builder::{
    Contact, HeaderObject, HttpMethod, License, MediaTypeObject, OpenApiDocument, OpenApiError, Operation,
    Parameter, ParameterLocation, PathItem, RequestBody, ResponseObject, SchemaRef, SecurityScheme, Server,
    Tag,
};
use serde_json::{Value, json};

const GET: HttpMethod = HttpMethod::Get;

fn doc() -> OpenApiDocument {
    OpenApiDocument::new("Library", "1.0")
}

fn ok() -> Operation {
    Operation::new().response("200", ResponseObject::new("OK"))
}

fn string_schema() -> SchemaRef {
    SchemaRef::inline(json!({"type": "string"}))
}

#[test]
fn builds_openapi_31() -> Result<(), OpenApiError> {
    let doc = doc()
        .summary("Catalog API")
        .description("A public library catalog")
        .terms_of_service("https://example.com/terms")
        .contact(Contact::new().name("Support").url("https://example.com/help"))
        .license(License::new("MIT").identifier("MIT"))
        .server(Server::new("https://example.com").description("Production"))
        .tag(Tag::new("Books").description("The book catalog"))
        .schema("Book", json!({"type": "object"}))
        .security_scheme("bearer", SecurityScheme::bearer_jwt().description("An API token"))
        .security_scheme("basic", SecurityScheme::http_basic())
        .security_scheme("headerKey", SecurityScheme::api_key_header("X-Key"))
        .security_scheme("queryKey", SecurityScheme::api_key_query("key"))
        .security_scheme("cookieKey", SecurityScheme::api_key_cookie("key"))
        .default_security("bearer", [])
        .operation(
            HttpMethod::Post,
            "/books",
            Operation::new()
                .operation_id("createBook")
                .tag("Books")
                .summary("Add a book")
                .description("Adds a title to the catalog.")
                .parameter(
                    Parameter::new("dry_run", ParameterLocation::Query, string_schema())
                        .description("Preview the write")
                        .required(true),
                )
                .parameter(Parameter::new(
                    "X-Source",
                    ParameterLocation::Header,
                    string_schema(),
                ))
                .parameter(Parameter::new(
                    "locale",
                    ParameterLocation::Cookie,
                    string_schema(),
                ))
                .request_body(
                    RequestBody::json_ref("Book")
                        .required(true)
                        .description("New book"),
                )
                .response(
                    "201",
                    ResponseObject::json_ref("Created", "Book").header(
                        "Location",
                        HeaderObject::new(string_schema())
                            .description("Book URL")
                            .required(true),
                    ),
                )
                .security("headerKey", []),
        )
        .route(GET, "/books/{id}", "Books", "Find a book");

    let value: Value = serde_json::from_str(&doc.to_json_pretty()?)?;
    assert_eq!(value["openapi"], "3.1.0");
    assert_eq!(
        value["info"],
        json!({
            "title": "Library", "version": "1.0", "summary": "Catalog API",
            "description": "A public library catalog", "termsOfService": "https://example.com/terms",
            "contact": {"name": "Support", "url": "https://example.com/help"},
            "license": {"name": "MIT", "identifier": "MIT"}
        })
    );
    assert_eq!(
        value["servers"],
        json!([{"url": "https://example.com", "description": "Production"}])
    );
    assert_eq!(
        value["tags"],
        json!([{"name": "Books", "description": "The book catalog"}])
    );
    assert_eq!(value["security"], json!([{"bearer": []}]));
    assert_eq!(
        value["components"]["securitySchemes"],
        json!({
            "basic": {"type": "http", "scheme": "basic"},
            "bearer": {"type": "http", "scheme": "bearer", "bearerFormat": "JWT", "description": "An API token"},
            "headerKey": {"type": "apiKey", "in": "header", "name": "X-Key"},
            "queryKey": {"type": "apiKey", "in": "query", "name": "key"},
            "cookieKey": {"type": "apiKey", "in": "cookie", "name": "key"}
        })
    );
    let post = &value["paths"]["/books"]["post"];
    assert_eq!(post["operationId"], "createBook");
    assert_eq!(post["security"], json!([{"headerKey": []}]));
    assert_eq!(post["parameters"][0]["in"], "query");
    assert_eq!(post["parameters"][1]["in"], "header");
    assert_eq!(post["parameters"][2]["in"], "cookie");
    assert_eq!(post["requestBody"]["required"], true);
    assert_eq!(
        post["requestBody"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/Book"
    );
    assert_eq!(post["responses"]["201"]["headers"]["Location"]["required"], true);
    assert_eq!(
        post["responses"]["201"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/Book"
    );

    let get = &value["paths"]["/books/{id}"]["get"];
    assert_eq!(get["summary"], "Find a book");
    assert_eq!(
        get["parameters"],
        json!([{"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}])
    );
    assert_eq!(get["responses"], json!({"200": {"description": "OK"}}));
    assert!(get.get("security").is_none());
    Ok(())
}

#[test]
fn compact_json_is_deterministic_and_omits_empty_optional_fields() -> Result<(), OpenApiError> {
    assert_eq!(
        doc().to_json()?,
        r#"{"openapi":"3.1.0","info":{"title":"Library","version":"1.0"},"paths":{}}"#
    );
    let first = doc()
        .operation(GET, "/z", ok())
        .operation(GET, "/a", ok())
        .schema("Z", json!(true))
        .schema("A", json!(false));
    let second = doc()
        .operation(GET, "/a", ok())
        .operation(GET, "/z", ok())
        .schema("A", json!(false))
        .schema("Z", json!(true));
    assert_eq!(first.to_json()?, second.to_json()?);
    assert_eq!(
        first.to_json()?,
        r#"{"openapi":"3.1.0","info":{"title":"Library","version":"1.0"},"paths":{"/a":{"get":{"responses":{"200":{"description":"OK"}}}},"/z":{"get":{"responses":{"200":{"description":"OK"}}}}},"components":{"schemas":{"A":false,"Z":true}}}"#
    );
    Ok(())
}

#[test]
fn supports_shared_path_parameters_and_operation_overrides() -> Result<(), OpenApiError> {
    let mut doc = doc().operation(GET, "/book-{id}", ok().no_security());
    doc.paths
        .get_mut("/book-{id}")
        .expect("path exists")
        .parameters
        .push(Parameter::path("id", string_schema()));
    assert!(
        doc.insert_operation(
            HttpMethod::Trace,
            "/book-{id}",
            ok().parameter(Parameter::path("id", SchemaRef::inline(true.into())))
        )
        .is_none()
    );
    assert!(
        doc.insert_operation(HttpMethod::Trace, "/book-{id}", ok())
            .is_some()
    );
    let json: Value = serde_json::from_str(&doc.to_json()?)?;
    assert_eq!(json["paths"]["/book-{id}"]["parameters"][0]["name"], "id");
    assert_eq!(json["paths"]["/book-{id}"]["get"]["security"], json!([]));
    doc.paths.insert(
        "/items/{id}".into(),
        PathItem::default().parameter(Parameter::path("id", string_schema())),
    );
    doc.validate()
}

#[test]
fn parses_supported_http_methods() {
    for (name, method) in [
        ("get", GET),
        ("post", HttpMethod::Post),
        ("put", HttpMethod::Put),
        ("patch", HttpMethod::Patch),
        ("delete", HttpMethod::Delete),
        ("head", HttpMethod::Head),
        ("options", HttpMethod::Options),
        ("trace", HttpMethod::Trace),
    ] {
        assert_eq!(name.to_uppercase().parse().ok(), Some(method));
        assert_eq!(method.as_str(), name);
    }
    assert!(
        matches!("CONNECT".parse::<HttpMethod>(), Err(OpenApiError::UnsupportedMethod(method)) if method == "CONNECT")
    );
}

#[test]
fn rejects_empty_metadata_and_guards_both_serializers() {
    let doc = OpenApiDocument::new(" \t", "1.0");
    assert!(matches!(doc.validate(), Err(OpenApiError::EmptyTitle)));
    assert!(matches!(doc.to_json(), Err(OpenApiError::EmptyTitle)));
    assert!(matches!(doc.to_json_pretty(), Err(OpenApiError::EmptyTitle)));
    assert!(matches!(
        OpenApiDocument::new("Books", " \n").validate(),
        Err(OpenApiError::EmptyVersion)
    ));
}

#[test]
fn rejects_invalid_path_templates() {
    for path in [
        "books",
        "/has space",
        "/bad\u{7f}",
        "/books?a=1",
        "/books#x",
        "/{",
        "/}",
        "/{}",
        "/{{id}}",
        "/{id/name}",
    ] {
        let doc = doc().operation(GET, path, ok());
        assert!(matches!(doc.validate(), Err(OpenApiError::InvalidPath(invalid)) if invalid == path));
    }
    let repeated = doc().route(GET, "/{id}/books/{id}", "Books", "Find");
    assert!(
        matches!(repeated.validate(), Err(OpenApiError::DuplicatePathTemplateParameter {name, ..}) if name == "id")
    );
    let equivalent = doc().route(GET, "/{id}/books", "Books", "Find").route(
        HttpMethod::Post,
        "/{slug}/books",
        "Books",
        "Add",
    );
    assert!(matches!(
        equivalent.validate(),
        Err(OpenApiError::ConflictingPaths { .. })
    ));
}

#[test]
fn rejects_missing_extra_optional_and_duplicate_parameters() {
    let query = Parameter::new("id", ParameterLocation::Query, string_schema());
    let path_parameter = Parameter::path("id", string_schema());
    assert!(
        matches!(doc().operation(GET, "/{id}", ok().parameter(query)).validate(),
        Err(OpenApiError::MissingPathParameter {name, ..}) if name == "id")
    );
    assert!(
        matches!(doc().operation(GET, "/books", ok().parameter(path_parameter.clone())).validate(),
        Err(OpenApiError::ExtraPathParameter {name, ..}) if name == "id")
    );
    assert!(
        matches!(doc().operation(GET, "/{id}", ok().parameter(path_parameter.clone().required(false))).validate(),
        Err(OpenApiError::OptionalPathParameter {name, ..}) if name == "id")
    );
    assert!(
        matches!(doc().operation(GET, "/{id}", ok().parameter(path_parameter.clone()).parameter(path_parameter)).validate(),
        Err(OpenApiError::DuplicateParameter {name, ..}) if name == "id")
    );
}

#[test]
fn validates_each_operation_and_response_key() -> Result<(), OpenApiError> {
    assert!(matches!(
        doc().operation(GET, "/books", Operation::new()).validate(),
        Err(OpenApiError::EmptyResponses { .. })
    ));
    for status in ["99", "099", "+200", "20X", "600", "2xx", "6XX", "Default", "200 "] {
        let bad = doc().operation(
            GET,
            "/books",
            Operation::new().response(status, ResponseObject::new("Example")),
        );
        assert!(
            matches!(bad.validate(), Err(OpenApiError::InvalidStatusCode {status: invalid, ..}) if invalid == status)
        );
    }
    let all = ["100", "599", "default", "1XX", "2XX", "3XX", "4XX", "5XX"]
        .into_iter()
        .fold(ok(), |op, key| op.response(key, ResponseObject::new("Example")));
    doc().operation(GET, "/books", all).validate()?;
    let duplicate = doc()
        .operation(GET, "/books", ok().operation_id("repeated"))
        .operation(HttpMethod::Post, "/other", ok().operation_id("repeated"));
    assert!(matches!(duplicate.validate(), Err(OpenApiError::DuplicateOperationId(id)) if id == "repeated"));
    let body = doc().operation(GET, "/books", ok().request_body(RequestBody::default()));
    assert!(matches!(
        body.validate(),
        Err(OpenApiError::EmptyRequestContent { .. })
    ));
    Ok(())
}

#[test]
fn validates_schema_references_in_each_schema_position() -> Result<(), OpenApiError> {
    let reference = SchemaRef::ref_to("Missing");
    let operations = [
        ok().parameter(Parameter::new("q", ParameterLocation::Query, reference.clone())),
        ok().request_body(RequestBody::json_ref("Missing")),
        ok().response("400", ResponseObject::json_ref("Problem", "Missing")),
        ok().response(
            "200",
            ResponseObject::new("OK").header("Location", HeaderObject::new(reference)),
        ),
    ];
    for operation in operations {
        assert!(matches!(doc().operation(GET, "/books", operation).validate(),
             Err(OpenApiError::DanglingSchemaRef(reference)) if reference == "#/components/schemas/Missing"));
    }
    let mut shared = doc().operation(GET, "/{id}", ok());
    shared
        .paths
        .get_mut("/{id}")
        .expect("path exists")
        .parameters
        .push(Parameter::path("id", SchemaRef::ref_to("Missing")));
    assert!(matches!(
        shared.validate(),
        Err(OpenApiError::DanglingSchemaRef(_))
    ));

    let nested = |reference| json!({"properties": {"items": {"items": {"$ref": reference}}}});
    let broken = doc().schema("Books", nested("#/components/schemas/Missing"));
    assert!(matches!(
        broken.validate(),
        Err(OpenApiError::DanglingSchemaRef(_))
    ));
    let leaf =
        json!({"type": "object", "properties": {"id": {"type": "integer"}}, "additionalProperties": false});
    let non_schema_ref = doc()
        .schema("Book", leaf.clone())
        .schema("Bad", json!({"$ref": "#/components/schemas/Book/type"}));
    assert!(matches!(
        non_schema_ref.validate(),
        Err(OpenApiError::DanglingSchemaRef(reference)) if reference == "#/components/schemas/Book/type"
    ));

    let valid = doc()
        .schema("Book", leaf)
        .schema("Books", nested("#/components/schemas/%42ook/properties/id"))
        .schema(
            "BoolTarget",
            json!({"$ref": "#/components/schemas/Book/additionalProperties"}),
        )
        .schema(
            "Example",
            json!({"examples": [{"$ref": "#/components/schemas/Literal"}]}),
        )
        .schema("Remote", json!({"$ref": "https://example.com/schema.json"}))
        .operation(
            GET,
            "/example",
            ok().response(
                "200",
                ResponseObject::new("Example").content(
                    "application/json",
                    MediaTypeObject::from_schema_ref("Book")
                        .example(json!({"$ref": "#/components/schemas/Literal"})),
                ),
            ),
        );
    valid.validate()
}

#[test]
fn validates_security_requirements_and_component_names() {
    for document in [
        doc().default_security("token", []),
        doc().operation(GET, "/books", ok().security("token", [])),
    ] {
        assert!(
            matches!(document.validate(), Err(OpenApiError::MissingSecurityScheme(name)) if name == "token")
        );
    }
    assert!(matches!(doc().schema("invalid/name", json!(true)).validate(),
        Err(OpenApiError::InvalidComponentName(name)) if name == "invalid/name"));
}

#[test]
fn preserves_the_serialization_error_source() {
    let error = serde_json::from_str::<Value>("{").expect_err("malformed JSON");
    let error: OpenApiError = error.into();
    assert!(matches!(error, OpenApiError::Serialization(_)));
    assert!(std::error::Error::source(&error).is_some());
}
