use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::{Value, json};

use crate::{
    Contact, HttpMethod, License, OpenApiError, OpenApiInfo, Operation, Parameter, ResponseObject, SchemaRef,
    SecurityRequirement, SecurityScheme, Server, Tag, validation,
};

/// An OpenAPI 3.1.0 document.
///
/// ```
/// use laravel_rust_openapi_builder::{HttpMethod, OpenApiDocument};
/// let doc = OpenApiDocument::new("Library", "1.0")
///     .route(HttpMethod::Get, "/books/{id}", "Books", "Find a book");
/// let json = doc.to_json()?;
/// # Ok::<(), laravel_rust_openapi_builder::OpenApiError>(())
/// ```
#[derive(Clone, Debug, Serialize)]
#[non_exhaustive]
pub struct OpenApiDocument {
    openapi: &'static str,
    /// API metadata.
    pub info: OpenApiInfo,
    /// Servers where the API is available.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub servers: Vec<Server>,
    /// Tags used to group operations.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<Tag>,
    /// Path items by path template.
    pub paths: BTreeMap<String, PathItem>,
    /// Reusable schemas and security schemes.
    #[serde(skip_serializing_if = "Components::is_empty")]
    pub components: Components,
    /// Security alternatives inherited by operations with no override.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub security: Vec<SecurityRequirement>,
}

impl OpenApiDocument {
    /// Start a document with its API title and version. See [`OpenApiDocument`] for an example.
    pub fn new(title: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            openapi: "3.1.0",
            info: OpenApiInfo::new(title, version),
            servers: Vec::new(),
            tags: Vec::new(),
            paths: BTreeMap::new(),
            components: Components::default(),
            security: Vec::new(),
        }
    }

    /// Set a short description of the API.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::OpenApiDocument;
    /// let doc = OpenApiDocument::new("Library", "1.0").summary("Public catalog API");
    /// ```
    pub fn summary(mut self, summary: impl Into<String>) -> Self {
        self.info.summary = Some(summary.into());
        self
    }

    /// Set the API's Markdown description.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::OpenApiDocument;
    /// let doc = OpenApiDocument::new("Library", "1.0").description("Search the library catalog.");
    /// ```
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.info.description = Some(description.into());
        self
    }

    /// Set the URL of the terms of service.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::OpenApiDocument;
    /// let doc = OpenApiDocument::new("Library", "1.0").terms_of_service("https://example.com/terms");
    /// ```
    pub fn terms_of_service(mut self, url: impl Into<String>) -> Self {
        self.info.terms_of_service = Some(url.into());
        self
    }

    /// Add a server where the API is available.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::{OpenApiDocument, Server};
    /// let doc = OpenApiDocument::new("Library", "1.0").server(Server::new("https://example.com"));
    /// ```
    pub fn server(mut self, server: Server) -> Self {
        self.servers.push(server);
        self
    }

    /// Add a tag that describes a group of operations.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::{OpenApiDocument, Tag};
    /// let doc = OpenApiDocument::new("Library", "1.0").tag(Tag::new("Books"));
    /// ```
    pub fn tag(mut self, tag: Tag) -> Self {
        self.tags.push(tag);
        self
    }

    /// Set the API contact.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::{Contact, OpenApiDocument};
    /// let doc = OpenApiDocument::new("Library", "1.0").contact(Contact::new().name("Support"));
    /// ```
    pub fn contact(mut self, contact: Contact) -> Self {
        self.info.contact = Some(contact);
        self
    }

    /// Set the API license.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::{License, OpenApiDocument};
    /// let doc = OpenApiDocument::new("Library", "1.0").license(License::new("MIT").identifier("MIT"));
    /// ```
    pub fn license(mut self, license: License) -> Self {
        self.info.license = Some(license);
        self
    }

    /// Add or replace a named security scheme.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::{OpenApiDocument, SecurityScheme};
    /// let doc = OpenApiDocument::new("Library", "1.0")
    ///     .security_scheme("token", SecurityScheme::bearer_jwt());
    /// ```
    pub fn security_scheme(mut self, name: impl Into<String>, scheme: SecurityScheme) -> Self {
        self.components.security_schemes.insert(name.into(), scheme);
        self
    }

    /// Add a default security alternative with one named scheme.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::{OpenApiDocument, SecurityScheme};
    /// let doc = OpenApiDocument::new("Library", "1.0")
    ///     .security_scheme("token", SecurityScheme::bearer_jwt())
    ///     .default_security("token", []);
    /// ```
    pub fn default_security(
        mut self,
        name: impl Into<String>,
        scopes: impl IntoIterator<Item = String>,
    ) -> Self {
        self.security
            .push(BTreeMap::from([(name.into(), scopes.into_iter().collect())]));
        self
    }

    /// Add or replace a named JSON Schema.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::OpenApiDocument;
    /// let doc = OpenApiDocument::new("Library", "1.0").schema("BookId", serde_json::json!({"type": "integer"}));
    /// ```
    pub fn schema(mut self, name: impl Into<String>, schema: Value) -> Self {
        self.components.schemas.insert(name.into(), schema);
        self
    }

    /// Add or replace an operation on a path.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::{HttpMethod, OpenApiDocument, Operation, ResponseObject};
    /// let doc = OpenApiDocument::new("Library", "1.0").operation(
    ///     HttpMethod::Get, "/books", Operation::new().response("200", ResponseObject::new("OK")),
    /// );
    /// ```
    pub fn operation(mut self, method: HttpMethod, path: impl Into<String>, operation: Operation) -> Self {
        self.insert_operation(method, path, operation);
        self
    }

    /// Insert an operation and return the previous operation on that method and path, if any.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::{HttpMethod, OpenApiDocument, Operation};
    /// let mut doc = OpenApiDocument::new("Library", "1.0");
    /// assert!(doc.insert_operation(HttpMethod::Get, "/books", Operation::new()).is_none());
    /// ```
    pub fn insert_operation(
        &mut self,
        method: HttpMethod,
        path: impl Into<String>,
        operation: Operation,
    ) -> Option<Operation> {
        self.paths
            .entry(path.into())
            .or_default()
            .operations
            .insert(method, operation)
    }

    /// Access an operation for further editing.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::{HttpMethod, OpenApiDocument};
    /// let mut doc = OpenApiDocument::new("Library", "1.0")
    ///     .route(HttpMethod::Get, "/books", "Books", "List books");
    /// if let Some(operation) = doc.operation_mut(HttpMethod::Get, "/books") {
    ///     operation.operation_id = Some("listBooks".into());
    /// }
    /// ```
    pub fn operation_mut(&mut self, method: HttpMethod, path: &str) -> Option<&mut Operation> {
        self.paths.get_mut(path)?.operations.get_mut(&method)
    }

    /// Add or replace an operation with a tag, summary, string path parameters, and a `200 OK`
    /// response. See [`OpenApiDocument`] for an example.
    pub fn route(
        self,
        method: HttpMethod,
        path: impl Into<String>,
        tag: impl Into<String>,
        summary: impl Into<String>,
    ) -> Self {
        let path = path.into();
        let operation = route_operation(&path).tag(tag).summary(summary);
        self.operation(method, path, operation)
    }

    /// Check document structure, operation IDs, and local schema and security references.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::{OpenApiDocument, OpenApiError};
    /// assert!(matches!(OpenApiDocument::new(" ", "1.0").validate(), Err(OpenApiError::EmptyTitle)));
    /// ```
    pub fn validate(&self) -> Result<(), OpenApiError> {
        validation::validate(self)
    }

    /// Validate and serialize as compact JSON. See [`OpenApiDocument`] for an example.
    pub fn to_json(&self) -> Result<String, OpenApiError> {
        self.validate()?;
        Ok(serde_json::to_string(self)?)
    }

    /// Validate and serialize as indented JSON.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::OpenApiDocument;
    /// assert!(OpenApiDocument::new("Library", "1.0").to_json_pretty()?.contains('\n'));
    /// # Ok::<(), laravel_rust_openapi_builder::OpenApiError>(())
    /// ```
    pub fn to_json_pretty(&self) -> Result<String, OpenApiError> {
        self.validate()?;
        Ok(serde_json::to_string_pretty(self)?)
    }
}

/// Operations and shared parameters on one path.
///
/// ```
/// use laravel_rust_openapi_builder::{PathItem, Parameter, SchemaRef};
/// let item = PathItem::default().parameter(Parameter::path("id", SchemaRef::ref_to("BookId")));
/// ```
#[derive(Clone, Debug, Default, Serialize)]
#[non_exhaustive]
pub struct PathItem {
    /// Parameters that apply to every operation, unless overridden by an operation.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<Parameter>,
    /// Operations by HTTP method.
    #[serde(flatten)]
    pub operations: BTreeMap<HttpMethod, Operation>,
}

impl PathItem {
    /// Add a shared parameter. See [`PathItem`] for an example.
    pub fn parameter(mut self, parameter: Parameter) -> Self {
        self.parameters.push(parameter);
        self
    }
}

/// The named schemas and security schemes shared by operations.
///
/// ```
/// use laravel_rust_openapi_builder::Components;
/// assert!(Components::default().is_empty());
/// ```
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Components {
    /// JSON Schemas by name.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub schemas: BTreeMap<String, Value>,
    /// Security schemes by name.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub security_schemes: BTreeMap<String, SecurityScheme>,
}

impl Components {
    /// Return whether the document defines any components. See [`Components`] for an example.
    pub fn is_empty(&self) -> bool {
        self.schemas.is_empty() && self.security_schemes.is_empty()
    }
}

pub(crate) fn route_operation(path: &str) -> Operation {
    let mut operation = Operation::new().response("200", ResponseObject::new("OK"));
    if let Ok(names) = validation::path_parameters(path) {
        operation.parameters = names
            .into_iter()
            .map(|name| Parameter::path(name, SchemaRef::inline(json!({"type": "string"}))))
            .collect();
    }
    operation
}
