use std::collections::{BTreeMap, BTreeSet};

#[cfg(feature = "schemars")]
use serde_json::Map;
use serde_json::Value;

use crate::{
    HttpMethod, MediaTypeObject, OpenApiDocument, Parameter, ParameterLocation, SecurityRequirement,
};

/// A validation, serialization, or HTTP method parsing error.
///
/// ```
/// use laravel_rust_openapi_builder::{HttpMethod, OpenApiError};
/// assert!(matches!("CONNECT".parse::<HttpMethod>(), Err(OpenApiError::UnsupportedMethod(_))));
/// ```
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum OpenApiError {
    /// The API title is blank.
    #[error("the API title must not be blank")]
    EmptyTitle,
    /// The API version is blank.
    #[error("the API version must not be blank")]
    EmptyVersion,
    /// The path is not a valid OpenAPI path template.
    #[error("invalid OpenAPI path {0:?}")]
    InvalidPath(String),
    /// The path template contains the parameter name more than once.
    #[error("path {path:?} repeats template parameter {name:?}")]
    DuplicatePathTemplateParameter {
        /// Path template.
        path: String,
        /// Repeated parameter name.
        name: String,
    },
    /// The document has two templates that differ only in parameter names.
    #[error("paths {first:?} and {second:?} have the same template hierarchy")]
    ConflictingPaths {
        /// First path template.
        first: String,
        /// Second path template.
        second: String,
    },
    /// An operation lacks a declaration for a path parameter.
    #[error("{method} {path:?} is missing path parameter {name:?}")]
    MissingPathParameter {
        /// Operation method.
        method: HttpMethod,
        /// Path template.
        path: String,
        /// Missing parameter name.
        name: String,
    },
    /// A declaration names a path parameter absent from the template.
    #[error("path parameter {name:?} does not appear in path {path:?}")]
    ExtraPathParameter {
        /// Path template.
        path: String,
        /// Declared parameter name.
        name: String,
    },
    /// A declared path parameter must be required.
    #[error("path parameter {name:?} on {path:?} must be required")]
    OptionalPathParameter {
        /// Path template.
        path: String,
        /// Optional parameter name.
        name: String,
    },
    /// A path item or operation declares the same parameter twice.
    #[error("duplicate parameter {name:?} on path {path:?}")]
    DuplicateParameter {
        /// Path template.
        path: String,
        /// Repeated parameter name.
        name: String,
    },
    /// More than one operation uses the same operation ID.
    #[error("duplicate operationId {0:?}")]
    DuplicateOperationId(String),
    /// An operation has no responses.
    #[error("{method} {path:?} has no responses")]
    EmptyResponses {
        /// Operation method.
        method: HttpMethod,
        /// Path template.
        path: String,
    },
    /// The response key is not an allowed status code, range, or `default`.
    #[error("invalid OpenAPI response status {status:?} on {method} {path:?}")]
    InvalidStatusCode {
        /// Operation method.
        method: HttpMethod,
        /// Path template.
        path: String,
        /// Serialized response key.
        status: String,
    },
    /// A request body declares no content types.
    #[error("{method} {path:?} has a request body with no media types")]
    EmptyRequestContent {
        /// Operation method.
        method: HttpMethod,
        /// Path template.
        path: String,
    },
    /// A local schema reference cannot be resolved.
    #[error("unresolved local schema reference {0:?}")]
    DanglingSchemaRef(String),
    /// A security requirement names an undefined scheme.
    #[error("undefined security scheme {0:?}")]
    MissingSecurityScheme(String),
    /// A component name contains characters outside the OpenAPI component name grammar.
    #[error("invalid OpenAPI component name {0:?}")]
    InvalidComponentName(String),
    /// The method is outside the OpenAPI 3.1 operation set.
    #[error("unsupported OpenAPI HTTP method {0:?}")]
    UnsupportedMethod(String),
    /// Serializing a document or derived schema failed.
    #[error("could not serialize OpenAPI JSON: {0}")]
    Serialization(#[from] serde_json::Error),
}

pub(crate) fn path_parameters(path: &str) -> Result<Vec<&str>, OpenApiError> {
    let invalid = || OpenApiError::InvalidPath(path.to_owned());
    if !path.starts_with('/')
        || path
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control() || matches!(ch, '?' | '#'))
    {
        return Err(invalid());
    }

    let mut names = Vec::new();
    let mut seen = BTreeSet::new();
    let mut start = None;
    for (index, ch) in path.char_indices() {
        match (ch, start) {
            ('{', None) => start = Some(index + 1),
            ('}', Some(begin)) if begin < index => {
                let name = &path[begin..index];
                if !seen.insert(name) {
                    return Err(OpenApiError::DuplicatePathTemplateParameter {
                        path: path.to_owned(),
                        name: name.to_owned(),
                    });
                }
                names.push(name);
                start = None;
            }
            ('{' | '}', _) | ('/', Some(_)) => return Err(invalid()),
            _ => {}
        }
    }
    if start.is_some() {
        return Err(invalid());
    }
    Ok(names)
}

fn path_shape(path: &str) -> String {
    let mut shape = String::new();
    let mut inside = false;
    for ch in path.chars() {
        match ch {
            '{' => {
                shape.push_str("{}");
                inside = true;
            }
            '}' => inside = false,
            _ if !inside => shape.push(ch),
            _ => {}
        }
    }
    shape
}

pub(crate) fn valid_component_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

pub(crate) fn validate(doc: &OpenApiDocument) -> Result<(), OpenApiError> {
    if doc.info.title.trim().is_empty() {
        return Err(OpenApiError::EmptyTitle);
    }
    if doc.info.version.trim().is_empty() {
        return Err(OpenApiError::EmptyVersion);
    }
    for name in doc
        .components
        .schemas
        .keys()
        .chain(doc.components.security_schemes.keys())
    {
        if !valid_component_name(name) {
            return Err(OpenApiError::InvalidComponentName(name.clone()));
        }
    }
    validate_security(doc, &doc.security)?;
    for schema in doc.components.schemas.values() {
        validate_schema(doc, schema)?;
    }

    let mut ids = BTreeSet::new();
    let mut shapes = BTreeMap::new();
    for (path, item) in &doc.paths {
        let names = path_parameters(path)?;
        if let Some(first) = shapes.insert(path_shape(path), path) {
            return Err(OpenApiError::ConflictingPaths {
                first: first.clone(),
                second: path.clone(),
            });
        }
        let shared = validate_parameters(doc, path, &names, &item.parameters)?;
        for (&method, operation) in &item.operations {
            if let Some(id) = &operation.operation_id
                && !ids.insert(id)
            {
                return Err(OpenApiError::DuplicateOperationId(id.clone()));
            }
            let local = validate_parameters(doc, path, &names, &operation.parameters)?;
            for name in &names {
                let key = (*name, ParameterLocation::Path);
                if !local.contains(&key) && !shared.contains(&key) {
                    return Err(OpenApiError::MissingPathParameter {
                        method,
                        path: path.clone(),
                        name: (*name).to_owned(),
                    });
                }
            }
            if operation.responses.is_empty() {
                return Err(OpenApiError::EmptyResponses {
                    method,
                    path: path.clone(),
                });
            }
            if let Some(body) = &operation.request_body {
                if body.content.is_empty() {
                    return Err(OpenApiError::EmptyRequestContent {
                        method,
                        path: path.clone(),
                    });
                }
                validate_content(doc, &body.content)?;
            }
            for (status, response) in &operation.responses {
                if !valid_status(status) {
                    return Err(OpenApiError::InvalidStatusCode {
                        method,
                        path: path.clone(),
                        status: status.clone(),
                    });
                }
                for header in response.headers.values() {
                    validate_schema(doc, header.schema.value())?;
                }
                validate_content(doc, &response.content)?;
            }
            if let Some(security) = &operation.security {
                validate_security(doc, security)?;
            }
        }
    }
    Ok(())
}

fn validate_parameters<'a>(
    doc: &OpenApiDocument,
    path: &str,
    names: &[&str],
    parameters: &'a [Parameter],
) -> Result<BTreeSet<(&'a str, ParameterLocation)>, OpenApiError> {
    let mut declared = BTreeSet::new();
    for parameter in parameters {
        let name = &parameter.name;
        if !declared.insert((name.as_str(), parameter.location)) {
            return Err(OpenApiError::DuplicateParameter {
                path: path.to_owned(),
                name: name.clone(),
            });
        }
        if parameter.location == ParameterLocation::Path {
            if !names.contains(&name.as_str()) {
                return Err(OpenApiError::ExtraPathParameter {
                    path: path.to_owned(),
                    name: name.clone(),
                });
            }
            if !parameter.required {
                return Err(OpenApiError::OptionalPathParameter {
                    path: path.to_owned(),
                    name: name.clone(),
                });
            }
        }
        validate_schema(doc, parameter.schema.value())?;
    }
    Ok(declared)
}

fn valid_status(status: &str) -> bool {
    matches!(
        status.as_bytes(),
        b"default" | [b'1'..=b'5', b'X', b'X'] | [b'1'..=b'5', b'0'..=b'9', b'0'..=b'9']
    )
}

fn validate_content(
    doc: &OpenApiDocument,
    content: &BTreeMap<String, MediaTypeObject>,
) -> Result<(), OpenApiError> {
    for schema in content.values().filter_map(|media| media.schema.as_ref()) {
        validate_schema(doc, schema.value())?;
    }
    Ok(())
}

fn validate_security(
    doc: &OpenApiDocument,
    alternatives: &[SecurityRequirement],
) -> Result<(), OpenApiError> {
    for name in alternatives.iter().flat_map(BTreeMap::keys) {
        if !doc.components.security_schemes.contains_key(name) {
            return Err(OpenApiError::MissingSecurityScheme(name.clone()));
        }
    }
    Ok(())
}

fn validate_schema(doc: &OpenApiDocument, schema: &Value) -> Result<(), OpenApiError> {
    let Some(schema) = schema.as_object() else {
        return Ok(());
    };
    for keyword in ["$ref", "$dynamicRef"] {
        if let Some(reference) = schema.get(keyword).and_then(Value::as_str)
            && let Some(fragment) = reference.strip_prefix('#')
        {
            let decoded = decode_fragment(fragment);
            let pointer = decoded.as_deref().unwrap_or(fragment);
            if let Some(tail) = pointer.strip_prefix("/components/schemas/") {
                let (name, suffix) = split_pointer(tail);
                let target = decoded
                    .as_ref()
                    .and_then(|_| doc.components.schemas.get(&unescape_token(name)))
                    .and_then(|value| value.pointer(suffix));
                if !matches!(target, Some(Value::Object(_) | Value::Bool(_))) {
                    return Err(OpenApiError::DanglingSchemaRef(reference.to_owned()));
                }
            }
        }
    }

    for (key, value) in schema {
        match schema_children(key) {
            Some(Children::One) => validate_schema(doc, value)?,
            Some(Children::Map) => {
                if let Some(entries) = value.as_object() {
                    for schema in entries.values() {
                        validate_schema(doc, schema)?;
                    }
                }
            }
            Some(Children::Array) => {
                if let Some(entries) = value.as_array() {
                    for schema in entries {
                        validate_schema(doc, schema)?;
                    }
                }
            }
            None => {}
        }
    }
    Ok(())
}

pub(crate) enum Children {
    One,
    Map,
    Array,
}

pub(crate) fn schema_children(keyword: &str) -> Option<Children> {
    match keyword {
        "additionalProperties"
        | "unevaluatedProperties"
        | "propertyNames"
        | "items"
        | "unevaluatedItems"
        | "contains"
        | "not"
        | "if"
        | "then"
        | "else"
        | "contentSchema" => Some(Children::One),
        "properties" | "patternProperties" | "dependentSchemas" | "$defs" | "definitions" => {
            Some(Children::Map)
        }
        "allOf" | "anyOf" | "oneOf" | "prefixItems" => Some(Children::Array),
        _ => None,
    }
}

/// Encode a JSON Pointer fragment with one component token.
pub(crate) fn component_pointer(name: &str) -> String {
    format!(
        "#{}",
        encode_fragment(&format!("/components/schemas/{}", escape_token(name)))
    )
}

pub(crate) fn escape_token(token: &str) -> String {
    token.replace('~', "~0").replace('/', "~1")
}

fn unescape_token(token: &str) -> String {
    token.replace("~1", "/").replace("~0", "~")
}

fn split_pointer(pointer: &str) -> (&str, &str) {
    pointer
        .find('/')
        .map_or((pointer, ""), |index| pointer.split_at(index))
}

pub(crate) fn encode_fragment(fragment: &str) -> String {
    use std::fmt::Write as _;

    let mut encoded = String::with_capacity(fragment.len());
    for byte in fragment.bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

pub(crate) fn decode_fragment(fragment: &str) -> Option<String> {
    let mut bytes = fragment.bytes();
    let mut decoded = Vec::with_capacity(fragment.len());
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let hi = char::from(bytes.next()?).to_digit(16)?;
            let lo = char::from(bytes.next()?).to_digit(16)?;
            decoded.push((hi * 16 + lo) as u8);
        } else {
            decoded.push(byte);
        }
    }
    String::from_utf8(decoded).ok()
}

#[cfg(feature = "schemars")]
pub(crate) fn object_children_mut(schema: &mut Map<String, Value>, mut visit: impl FnMut(&mut Value, &str)) {
    for (key, value) in schema {
        match schema_children(key) {
            Some(Children::One) => visit(value, &format!("/{}", escape_token(key))),
            Some(Children::Map) => {
                if let Some(entries) = value.as_object_mut() {
                    for (name, child) in entries {
                        visit(child, &format!("/{}/{}", escape_token(key), escape_token(name)));
                    }
                }
            }
            Some(Children::Array) => {
                if let Some(entries) = value.as_array_mut() {
                    for (index, child) in entries.iter_mut().enumerate() {
                        visit(child, &format!("/{}/{index}", escape_token(key)));
                    }
                }
            }
            None => {}
        }
    }
}
