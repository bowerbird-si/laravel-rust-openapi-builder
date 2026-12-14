use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use serde::Serialize;
use serde_json::Value;

use crate::OpenApiError;
use crate::validation::component_pointer;

/// API metadata. Start with [`OpenApiInfo::new`].
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OpenApiInfo {
    /// Display name of the API.
    pub title: String,
    /// Version of the API itself.
    pub version: String,
    /// Short description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Longer Markdown description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// URL of the terms of service.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terms_of_service: Option<String>,
    /// Contact information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact: Option<Contact>,
    /// License information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license: Option<License>,
}

impl OpenApiInfo {
    /// Set the required title and API version.
    ///
    /// ```
    /// use laravel_rust_openapi_builder::OpenApiInfo;
    /// let info = OpenApiInfo::new("Books", "1.0");
    /// assert_eq!(info.title, "Books");
    /// ```
    pub fn new(title: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            version: version.into(),
            summary: None,
            description: None,
            terms_of_service: None,
            contact: None,
            license: None,
        }
    }
}

/// Contact information for an API.
///
/// ```
/// use laravel_rust_openapi_builder::Contact;
/// let contact = Contact::new().name("Support").url("https://example.com/support");
/// ```
#[derive(Clone, Debug, Default, Serialize)]
#[non_exhaustive]
pub struct Contact {
    /// Contact name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Contact URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Contact email address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

impl Contact {
    /// Create an empty contact. See [`Contact`] for an example.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the contact name. See [`Contact`] for an example.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Set the contact URL. See [`Contact`] for an example.
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    /// Set the contact email address.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::Contact;
    /// # let address = String::new();
    /// let contact = Contact::new().email(address);
    /// ```
    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = Some(email.into());
        self
    }
}

/// License information for an API.
///
/// ```
/// use laravel_rust_openapi_builder::License;
/// let license = License::new("MIT").identifier("MIT");
/// ```
#[derive(Clone, Debug, Serialize)]
#[non_exhaustive]
pub struct License {
    /// License name.
    pub name: String,
    /// SPDX license expression.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifier: Option<String>,
    /// URL of the license text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl License {
    /// Create a license with its required name. See [`License`] for an example.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            identifier: None,
            url: None,
        }
    }

    /// Set an SPDX identifier and clear the URL. See [`License`] for an example.
    pub fn identifier(mut self, identifier: impl Into<String>) -> Self {
        self.identifier = Some(identifier.into());
        self.url = None;
        self
    }

    /// Set the license URL and clear the SPDX identifier.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::License;
    /// let license = License::new("Custom").url("https://example.com/license");
    /// ```
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self.identifier = None;
        self
    }
}

/// A server where the API is available.
///
/// ```
/// use laravel_rust_openapi_builder::Server;
/// let server = Server::new("https://example.com").description("Production");
/// ```
#[derive(Clone, Debug, Serialize)]
#[non_exhaustive]
pub struct Server {
    /// URL of the server.
    pub url: String,
    /// Description of the server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl Server {
    /// Create a server with its URL. See [`Server`] for an example.
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            description: None,
        }
    }

    /// Describe the server. See [`Server`] for an example.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// A tag that groups related operations.
///
/// ```
/// use laravel_rust_openapi_builder::Tag;
/// let tag = Tag::new("Books").description("Library catalog");
/// ```
#[derive(Clone, Debug, Serialize)]
#[non_exhaustive]
pub struct Tag {
    /// Tag name, also used in operation tags.
    pub name: String,
    /// Description of the tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl Tag {
    /// Create a tag with its name. See [`Tag`] for an example.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: None,
        }
    }

    /// Describe the tag. See [`Tag`] for an example.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// An HTTP method supported by an OpenAPI 3.1 path item.
///
/// ```
/// use laravel_rust_openapi_builder::HttpMethod;
/// assert_eq!("GET".parse::<HttpMethod>().ok(), Some(HttpMethod::Get));
/// assert_eq!(HttpMethod::Get.as_str(), "get");
/// ```
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum HttpMethod {
    /// DELETE.
    Delete,
    /// GET.
    Get,
    /// HEAD.
    Head,
    /// OPTIONS.
    Options,
    /// PATCH.
    Patch,
    /// POST.
    Post,
    /// PUT.
    Put,
    /// TRACE.
    Trace,
}

impl HttpMethod {
    /// Lowercase OpenAPI operation key. See [`HttpMethod`] for an example.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Delete => "delete",
            Self::Get => "get",
            Self::Head => "head",
            Self::Options => "options",
            Self::Patch => "patch",
            Self::Post => "post",
            Self::Put => "put",
            Self::Trace => "trace",
        }
    }
}

impl fmt::Display for HttpMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for HttpMethod {
    type Err = OpenApiError;

    fn from_str(method: &str) -> Result<Self, Self::Err> {
        match method.to_ascii_lowercase().as_str() {
            "delete" => Ok(Self::Delete),
            "get" => Ok(Self::Get),
            "head" => Ok(Self::Head),
            "options" => Ok(Self::Options),
            "patch" => Ok(Self::Patch),
            "post" => Ok(Self::Post),
            "put" => Ok(Self::Put),
            "trace" => Ok(Self::Trace),
            _ => Err(OpenApiError::UnsupportedMethod(method.to_owned())),
        }
    }
}

/// A JSON Schema or a reference to a reusable component.
///
/// ```
/// use laravel_rust_openapi_builder::SchemaRef;
/// use serde_json::json;
/// assert_eq!(serde_json::to_value(SchemaRef::ref_to("Book"))?,
///            json!({"$ref": "#/components/schemas/Book"}));
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Clone, Debug, Serialize)]
#[serde(transparent)]
pub struct SchemaRef(Value);

impl SchemaRef {
    /// Reference the named component schema. See [`SchemaRef`] for an example.
    pub fn ref_to(name: impl AsRef<str>) -> Self {
        Self(serde_json::json!({ "$ref": component_pointer(name.as_ref()) }))
    }

    /// Use a JSON Schema value in place.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::SchemaRef;
    /// let text = SchemaRef::inline(serde_json::json!({"type": "string"}));
    /// ```
    pub fn inline(value: Value) -> Self {
        Self(value)
    }

    pub(crate) fn value(&self) -> &Value {
        &self.0
    }
}

/// Where a parameter appears in an HTTP request.
///
/// ```
/// # use laravel_rust_openapi_builder::{ParameterLocation, Parameter, SchemaRef};
/// let cursor = Parameter::new("cursor", ParameterLocation::Query, SchemaRef::inline(true.into()));
/// ```
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum ParameterLocation {
    /// URL path template.
    Path,
    /// URL query string.
    Query,
    /// Request header.
    Header,
    /// Request cookie.
    Cookie,
}

/// An operation or path parameter.
///
/// ```
/// use laravel_rust_openapi_builder::{Parameter, SchemaRef};
/// let parameter = Parameter::path("book", SchemaRef::ref_to("BookId")).description("Book ID");
/// assert!(parameter.required);
/// ```
#[derive(Clone, Debug, Serialize)]
#[non_exhaustive]
pub struct Parameter {
    /// Name of the parameter.
    pub name: String,
    /// Where the parameter appears.
    #[serde(rename = "in")]
    pub location: ParameterLocation,
    /// Whether the parameter must be provided.
    pub required: bool,
    /// Description of the parameter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Schema of the parameter.
    pub schema: SchemaRef,
}

impl Parameter {
    /// Create a parameter. Path parameters start as required. See [`ParameterLocation`] for an example.
    pub fn new(name: impl Into<String>, location: ParameterLocation, schema: SchemaRef) -> Self {
        Self {
            name: name.into(),
            location,
            required: location == ParameterLocation::Path,
            description: None,
            schema,
        }
    }

    /// Create a required path parameter. See [`Parameter`] for an example.
    pub fn path(name: impl Into<String>, schema: SchemaRef) -> Self {
        Self::new(name, ParameterLocation::Path, schema)
    }

    /// Describe the parameter. See [`Parameter`] for an example.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set whether the parameter is required.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::{ParameterLocation, Parameter, SchemaRef};
    /// let query = Parameter::new("q", ParameterLocation::Query, SchemaRef::inline(true.into()))
    ///     .required(true);
    /// ```
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }
}

/// The schema and example for a media type.
///
/// ```
/// use laravel_rust_openapi_builder::MediaTypeObject;
/// let media = MediaTypeObject::from_schema_ref("Book").example(serde_json::json!({"id": 42}));
/// ```
#[derive(Clone, Debug, Default, Serialize)]
#[non_exhaustive]
pub struct MediaTypeObject {
    /// Schema of the payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema: Option<SchemaRef>,
    /// An example payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub example: Option<Value>,
}

impl MediaTypeObject {
    /// Describe a payload with a schema.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::{MediaTypeObject, SchemaRef};
    /// let media = MediaTypeObject::new(SchemaRef::inline(serde_json::json!({"type": "string"})));
    /// ```
    pub fn new(schema: SchemaRef) -> Self {
        Self {
            schema: Some(schema),
            example: None,
        }
    }

    /// Describe a payload with a reusable schema. See [`MediaTypeObject`] for an example.
    pub fn from_schema_ref(name: impl AsRef<str>) -> Self {
        Self::new(SchemaRef::ref_to(name))
    }

    /// Include an example of the payload. See [`MediaTypeObject`] for an example.
    pub fn example(mut self, example: Value) -> Self {
        self.example = Some(example);
        self
    }
}

/// The HTTP request body for an operation.
///
/// ```
/// use laravel_rust_openapi_builder::RequestBody;
/// let body = RequestBody::json_ref("NewBook").required(true).description("Book to add");
/// ```
#[derive(Clone, Debug, Default, Serialize)]
#[non_exhaustive]
pub struct RequestBody {
    /// Description of the request body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether a body must be sent.
    pub required: bool,
    /// Available media types and their schemas.
    pub content: BTreeMap<String, MediaTypeObject>,
}

impl RequestBody {
    /// Create a request body with one media type.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::{MediaTypeObject, RequestBody};
    /// let body = RequestBody::new("text/plain", MediaTypeObject::default());
    /// ```
    pub fn new(media_type: impl Into<String>, media: MediaTypeObject) -> Self {
        Self::default().content(media_type, media)
    }

    /// Describe a JSON body using a component schema. See [`RequestBody`] for an example.
    pub fn json_ref(name: impl AsRef<str>) -> Self {
        Self::new("application/json", MediaTypeObject::from_schema_ref(name))
    }

    /// Describe the request body. See [`RequestBody`] for an example.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set whether the request body is required. See [`RequestBody`] for an example.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Add or replace a media type.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::{MediaTypeObject, RequestBody};
    /// let body = RequestBody::json_ref("Book").content("text/plain", MediaTypeObject::default());
    /// ```
    pub fn content(mut self, media_type: impl Into<String>, media: MediaTypeObject) -> Self {
        self.content.insert(media_type.into(), media);
        self
    }
}

/// An HTTP response header.
///
/// ```
/// use laravel_rust_openapi_builder::{HeaderObject, SchemaRef};
/// let header = HeaderObject::new(SchemaRef::ref_to("BookId"))
///     .description("ID of the created book").required(true);
/// ```
#[derive(Clone, Debug, Serialize)]
#[non_exhaustive]
pub struct HeaderObject {
    /// Description of the header.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether the header is always present.
    pub required: bool,
    /// Schema of the header value.
    pub schema: SchemaRef,
}

impl HeaderObject {
    /// Describe a header value. See [`HeaderObject`] for an example.
    pub fn new(schema: SchemaRef) -> Self {
        Self {
            description: None,
            required: false,
            schema,
        }
    }

    /// Set the description of the header. See [`HeaderObject`] for an example.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set whether the header always appears. See [`HeaderObject`] for an example.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }
}

/// An HTTP response for one status code or range.
///
/// ```
/// use laravel_rust_openapi_builder::ResponseObject;
/// let response = ResponseObject::json_ref("Book found", "Book");
/// ```
#[derive(Clone, Debug, Serialize)]
#[non_exhaustive]
pub struct ResponseObject {
    /// Description of the response.
    pub description: String,
    /// Response headers by name.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub headers: BTreeMap<String, HeaderObject>,
    /// Available response media types and their schemas.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub content: BTreeMap<String, MediaTypeObject>,
}

impl ResponseObject {
    /// Describe a response without a body.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::ResponseObject;
    /// let response = ResponseObject::new("No content");
    /// ```
    pub fn new(description: impl Into<String>) -> Self {
        Self {
            description: description.into(),
            headers: BTreeMap::new(),
            content: BTreeMap::new(),
        }
    }

    /// Describe a JSON response using a component schema. See [`ResponseObject`] for an example.
    pub fn json_ref(description: impl Into<String>, name: impl AsRef<str>) -> Self {
        Self::new(description).content("application/json", MediaTypeObject::from_schema_ref(name))
    }

    /// Add or replace a response media type.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::{MediaTypeObject, ResponseObject};
    /// let response = ResponseObject::new("Report").content("text/plain", MediaTypeObject::default());
    /// ```
    pub fn content(mut self, media_type: impl Into<String>, media: MediaTypeObject) -> Self {
        self.content.insert(media_type.into(), media);
        self
    }

    /// Document a header or replace one already documented under that name.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::{HeaderObject, ResponseObject, SchemaRef};
    /// let response = ResponseObject::new("Created").header("Location", HeaderObject::new(SchemaRef::ref_to("Link")));
    /// ```
    pub fn header(mut self, name: impl Into<String>, header: HeaderObject) -> Self {
        self.headers.insert(name.into(), header);
        self
    }
}

/// One set of security schemes that must all be satisfied.
///
/// Scheme names map to the required scopes. A list of requirements describes alternatives.
///
/// ```
/// use laravel_rust_openapi_builder::SecurityRequirement;
/// let requirement = SecurityRequirement::from([("bearer".into(), vec![])]);
/// ```
pub type SecurityRequirement = BTreeMap<String, Vec<String>>;

/// An HTTP or API key security scheme.
///
/// ```
/// use laravel_rust_openapi_builder::SecurityScheme;
/// let bearer = SecurityScheme::bearer_jwt().description("Token issued by the API");
/// let key = SecurityScheme::api_key_header("X-API-Key");
/// ```
#[derive(Clone, Debug, Serialize)]
pub struct SecurityScheme {
    #[serde(flatten)]
    kind: SecurityKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum SecurityKind {
    Http {
        scheme: &'static str,
        #[serde(skip_serializing_if = "Option::is_none")]
        bearer_format: Option<&'static str>,
    },
    ApiKey {
        name: String,
        #[serde(rename = "in")]
        location: ApiKeyLocation,
    },
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
enum ApiKeyLocation {
    Header,
    Query,
    Cookie,
}

impl SecurityScheme {
    /// HTTP bearer authentication with JWT tokens. See [`SecurityScheme`] for an example.
    pub fn bearer_jwt() -> Self {
        Self {
            kind: SecurityKind::Http {
                scheme: "bearer",
                bearer_format: Some("JWT"),
            },
            description: None,
        }
    }

    /// HTTP Basic authentication.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::SecurityScheme;
    /// let basic = SecurityScheme::http_basic();
    /// ```
    pub fn http_basic() -> Self {
        Self {
            kind: SecurityKind::Http {
                scheme: "basic",
                bearer_format: None,
            },
            description: None,
        }
    }

    /// API key in a request header. See [`SecurityScheme`] for an example.
    pub fn api_key_header(name: impl Into<String>) -> Self {
        Self::api_key(name, ApiKeyLocation::Header)
    }

    /// API key in the URL query string.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::SecurityScheme;
    /// let key = SecurityScheme::api_key_query("token");
    /// ```
    pub fn api_key_query(name: impl Into<String>) -> Self {
        Self::api_key(name, ApiKeyLocation::Query)
    }

    /// API key in a request cookie.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::SecurityScheme;
    /// let key = SecurityScheme::api_key_cookie("token");
    /// ```
    pub fn api_key_cookie(name: impl Into<String>) -> Self {
        Self::api_key(name, ApiKeyLocation::Cookie)
    }

    /// Describe how to use the security scheme. See [`SecurityScheme`] for an example.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    fn api_key(name: impl Into<String>, location: ApiKeyLocation) -> Self {
        Self {
            kind: SecurityKind::ApiKey {
                name: name.into(),
                location,
            },
            description: None,
        }
    }
}

/// An operation on a path.
///
/// ```
/// use laravel_rust_openapi_builder::{Operation, ResponseObject};
/// let operation = Operation::new().summary("List books").operation_id("listBooks")
///     .tag("Books").response("200", ResponseObject::json_ref("OK", "Books"));
/// ```
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Operation {
    /// Tags used to group the operation.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Short summary of the operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Longer Markdown description of the operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Unique operation identifier within the document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation_id: Option<String>,
    /// Parameters defined by this operation.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<Parameter>,
    /// Request body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_body: Option<RequestBody>,
    /// Responses keyed by status code, range, or `default`.
    pub responses: BTreeMap<String, ResponseObject>,
    /// Security alternatives. An empty list disables inherited security.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security: Option<Vec<SecurityRequirement>>,
}

impl Operation {
    /// Create an operation. Add at least one response before validation. See [`Operation`] for an example.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a tag. See [`Operation`] for an example.
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }

    /// Set the operation summary. See [`Operation`] for an example.
    pub fn summary(mut self, summary: impl Into<String>) -> Self {
        self.summary = Some(summary.into());
        self
    }

    /// Set the operation description.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::Operation;
    /// let operation = Operation::new().description("Returns books in catalog order.");
    /// ```
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set the operation identifier. See [`Operation`] for an example.
    pub fn operation_id(mut self, id: impl Into<String>) -> Self {
        self.operation_id = Some(id.into());
        self
    }

    /// Add an operation parameter.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::{Operation, Parameter, SchemaRef};
    /// let operation = Operation::new().parameter(Parameter::path("id", SchemaRef::ref_to("BookId")));
    /// ```
    pub fn parameter(mut self, parameter: Parameter) -> Self {
        self.parameters.push(parameter);
        self
    }

    /// Set the request body.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::{Operation, RequestBody};
    /// let operation = Operation::new().request_body(RequestBody::json_ref("NewBook"));
    /// ```
    pub fn request_body(mut self, body: RequestBody) -> Self {
        self.request_body = Some(body);
        self
    }

    /// Add or replace a response for a status key. See [`Operation`] for an example.
    pub fn response(mut self, status: impl Into<String>, response: ResponseObject) -> Self {
        self.responses.insert(status.into(), response);
        self
    }

    /// Add an operation-level security alternative with one scheme.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::Operation;
    /// let operation = Operation::new().security("bearer", []);
    /// ```
    pub fn security(mut self, name: impl Into<String>, scopes: impl IntoIterator<Item = String>) -> Self {
        self.security
            .get_or_insert_default()
            .push(BTreeMap::from([(name.into(), scopes.into_iter().collect())]));
        self
    }

    /// Set an explicit empty list of alternatives to disable inherited security.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::Operation;
    /// assert_eq!(Operation::new().no_security().security, Some(vec![]));
    /// ```
    pub fn no_security(mut self) -> Self {
        self.security = Some(Vec::new());
        self
    }
}
