//! Verify feature-gated schema generation and component reuse.

#![cfg(feature = "schemars")]

use laravel_rust_openapi_builder::{
    HttpMethod, JsonSchema, OpenApiDocument, OpenApiError, Operation, RequestBody, ResponseObject,
};
use schemars::{Schema, SchemaGenerator};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(JsonSchema, Serialize)]
struct Library {
    books: Vec<Book>,
    featured: Option<Book>,
}

#[derive(JsonSchema, Serialize)]
struct Book {
    title: String,
    format: Format,
}

#[derive(JsonSchema, Serialize)]
enum Format {
    Text,
    Audio { minutes: u32 },
}

#[derive(JsonSchema, Serialize)]
struct Tree {
    children: Vec<Tree>,
}

#[test]
fn derives_nested_structs_enums_vectors_and_optional_fields() -> Result<(), OpenApiError> {
    let mut doc = OpenApiDocument::new("Library", "1.0");
    assert_eq!(serde_json::to_value(Format::Text)?, json!("Text"));
    assert_eq!(
        serde_json::to_value(Format::Audio { minutes: 5 })?,
        json!({"Audio": {"minutes": 5}})
    );
    let name = doc.register_schema::<Library>()?;
    assert_eq!(name, "Library");
    let schemas = &doc.components.schemas;
    assert_eq!(
        schemas["Library"]["properties"]["books"]["items"]["$ref"],
        "#/components/schemas/Book"
    );
    assert_eq!(
        schemas["Library"]["properties"]["featured"]["anyOf"][0]["$ref"],
        "#/components/schemas/Book"
    );
    assert_eq!(
        schemas["Library"]["properties"]["featured"]["anyOf"][1]["type"],
        "null"
    );
    assert_eq!(schemas["Library"]["required"], json!(["books"]));
    assert_eq!(
        schemas["Book"]["properties"]["format"]["$ref"],
        "#/components/schemas/Format"
    );
    assert!(schemas["Format"]["oneOf"].is_array());

    let doc = doc.operation(
        HttpMethod::Post,
        "/library",
        Operation::new()
            .request_body(RequestBody::json_ref(&name))
            .response("201", ResponseObject::json_ref("Created", &name)),
    );
    let output = doc.to_json()?;
    assert!(!output.contains(r#""$defs""#));
    assert!(!output.contains(r#""$schema""#));
    doc.validate()
}

#[test]
fn resolves_root_and_nested_collisions_and_rewrites_recursive_refs() -> Result<(), OpenApiError> {
    let mut doc = OpenApiDocument::new("Library", "1.0")
        .schema("Library", json!({"type": "string"}))
        .schema("Book", json!({"type": "integer"}))
        .schema("Book_2", json!({"type": "boolean"}));
    assert_eq!(doc.register_schema_named::<Library>("Library")?, "Library_2");
    assert_eq!(
        doc.components.schemas["Library_2"]["properties"]["books"]["items"]["$ref"],
        "#/components/schemas/Book_3"
    );
    assert_eq!(doc.components.schemas["Book"], json!({"type": "integer"}));

    let name = doc.register_schema_named::<Tree>("Branch")?;
    assert_eq!(
        doc.components.schemas[&name]["properties"]["children"]["items"]["$ref"],
        "#/components/schemas/Branch"
    );
    let doc = doc.with_schema::<String>()?;
    assert!(matches!(
        doc.clone().register_schema_named::<Tree>("bad/name"),
        Err(OpenApiError::InvalidComponentName(_))
    ));
    doc.validate()
}

struct NestedDefinitions;

impl JsonSchema for NestedDefinitions {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "NestedDefinitions".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        schemars::json_schema!({
            "properties": {
                "data": {"$ref": "#/$defs/Parent/properties/field%23key"}
            },
            "$defs": {
                "Parent": {
                    "$defs": {
                        "nested/name": {"type": "string", "$schema": "https://json-schema.org/draft/2020-12/schema"}
                    },
                    "properties": {
                        "field#key": {"$ref": "#/$defs/Parent/$defs/nested~1name"}
                    }
                }
            },
            "examples": [{"$ref": "#/$defs/a-literal-example"}]
        })
    }
}

#[test]
fn relocates_nested_definitions_and_reference_suffixes() -> Result<(), OpenApiError> {
    let mut doc = OpenApiDocument::new("Library", "1.0");
    let name = doc.register_schema::<NestedDefinitions>()?;
    let schemas = &doc.components.schemas;
    assert_eq!(
        schemas[&name]["properties"]["data"]["$ref"],
        "#/components/schemas/Parent/properties/field%23key"
    );
    assert_eq!(
        schemas["Parent"]["properties"]["field#key"]["$ref"],
        "#/components/schemas/nested_name"
    );
    assert_eq!(schemas["nested_name"], json!({"type": "string"}));
    assert_eq!(schemas[&name]["examples"][0]["$ref"], "#/$defs/a-literal-example");
    doc.validate()?;
    let json: Value = serde_json::from_str(&doc.to_json()?)?;
    assert!(json["components"]["schemas"]["Parent"].get("$defs").is_none());
    Ok(())
}

struct EmbeddedDialectResource;

impl JsonSchema for EmbeddedDialectResource {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "EmbeddedDialectResource".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        schemars::json_schema!({
            "type": "object",
            "properties": {
                "legacy": {"$ref": "#/$defs/LegacyTuple"}
            },
            "$defs": {
                "LegacyTuple": {
                    "$id": "https://example.com/schemas/legacy-tuple.json",
                    "$schema": "http://json-schema.org/draft-07/schema#",
                    "type": "array",
                    "items": [{"type": "string"}, {"type": "integer"}]
                }
            }
        })
    }
}

#[test]
fn preserves_dialect_on_embedded_id_resources() -> Result<(), OpenApiError> {
    let mut doc = OpenApiDocument::new("Library", "1.0");
    let name = doc.register_schema::<EmbeddedDialectResource>()?;
    let legacy = &doc.components.schemas["LegacyTuple"];
    assert_eq!(legacy["$id"], "https://example.com/schemas/legacy-tuple.json");
    assert_eq!(legacy["$schema"], "http://json-schema.org/draft-07/schema#");
    assert_eq!(
        doc.components.schemas[&name]["properties"]["legacy"]["$ref"],
        "#/components/schemas/LegacyTuple"
    );
    doc.validate()
}
