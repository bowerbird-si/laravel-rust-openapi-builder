//! Import routes and serve validated OpenAPI JSON in Laravel for Rust.
//!
//! Use [`import_routes`] with an application's route table and [`serve_openapi_json`] in a route
//! registration callback.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use ::laravel::axum::body::Bytes;
use ::laravel::http::{Response, header};
use ::laravel::routing::{RouteInfo, RouteTable, Router};

use crate::document::route_operation;
use crate::validation::path_parameters;
use crate::{HttpMethod, OpenApiDocument, OpenApiError};

/// Media type served by [`openapi_response`] and [`serve_openapi_json`].
///
/// ```
/// use laravel_rust_openapi_builder::OPENAPI_JSON_CONTENT_TYPE;
/// assert_eq!(OPENAPI_JSON_CONTENT_TYPE, "application/openapi+json; charset=utf-8");
/// ```
pub const OPENAPI_JSON_CONTENT_TYPE: &str = "application/openapi+json; charset=utf-8";

/// Filters and overrides for importing Laravel routes.
///
/// ```
/// use laravel_rust_openapi_builder::laravel::RouteImportOptions;
/// let options = RouteImportOptions::default()
///     .with_prefix("/api").exclude_prefix("/api/internal").with_default_tag("API")
///     .include_head(true).overwrite_existing(false);
/// ```
#[derive(Clone, Debug, Default)]
pub struct RouteImportOptions {
    prefix: Option<String>,
    excluded_prefixes: Vec<String>,
    include_head: bool,
    default_tag: Option<String>,
    overwrite_existing: bool,
}

impl RouteImportOptions {
    /// Include only paths at or below this prefix. See [`RouteImportOptions`] for an example.
    pub fn with_prefix(mut self, prefix: impl AsRef<str>) -> Self {
        self.prefix = Some(normalize_prefix(prefix.as_ref()));
        self
    }

    /// Skip paths at or below this prefix. Repeat to exclude several prefixes.
    /// See [`RouteImportOptions`] for an example.
    pub fn exclude_prefix(mut self, prefix: impl AsRef<str>) -> Self {
        self.excluded_prefixes.push(normalize_prefix(prefix.as_ref()));
        self
    }

    /// Include `HEAD` when Laravel reports it alongside `GET`. The default skips that `HEAD`.
    /// See [`RouteImportOptions`] for an example.
    pub fn include_head(mut self, include: bool) -> Self {
        self.include_head = include;
        self
    }

    /// Add this tag to each imported operation. See [`RouteImportOptions`] for an example.
    pub fn with_default_tag(mut self, tag: impl Into<String>) -> Self {
        self.default_tag = Some(tag.into());
        self
    }

    /// Replace existing operations on the same method and path. The default preserves them.
    /// See [`RouteImportOptions`] for an example.
    pub fn overwrite_existing(mut self, overwrite: bool) -> Self {
        self.overwrite_existing = overwrite;
        self
    }

    fn includes(&self, path: &str) -> bool {
        self.prefix
            .as_deref()
            .is_none_or(|prefix| matches_prefix(path, prefix))
            && !self
                .excluded_prefixes
                .iter()
                .any(|prefix| matches_prefix(path, prefix))
    }
}

/// Import and validate a Laravel route table, returning the number of operations inserted or replaced.
///
/// Optional trailing segments produce one path per accepted length. Fallback markers and
/// catch-all routes are skipped. Laravel 0.3 represents fallbacks as `GET` and `HEAD` routes
/// ending in `/{fallback}`. Ordinary routes with the same metadata are skipped too.
/// Routes that share a method and path across domains use the same OpenAPI operation.
/// If validation fails, the document is left untouched.
///
/// ```
/// use laravel::Application;
/// use laravel_rust_openapi_builder::{OpenApiDocument, laravel::{RouteImportOptions, import_routes}};
/// let app = Application::configure().for_testing(env!("CARGO_MANIFEST_DIR"))
///     .with_routing(|routing, _| {
///         routing.routes(|router| { router.get("api/books", || async { "books" }); });
///     }).create();
/// let mut doc = OpenApiDocument::new("Library", "1.0");
/// assert_eq!(import_routes(&mut doc, app.routes(), &RouteImportOptions::default().with_prefix("/api"))?, 1);
/// # Ok::<(), laravel_rust_openapi_builder::OpenApiError>(())
/// ```
pub fn import_routes(
    doc: &mut OpenApiDocument,
    routes: &RouteTable,
    options: &RouteImportOptions,
) -> Result<usize, OpenApiError> {
    let mut updated = doc.clone();
    let mut used_ids: BTreeSet<_> = doc
        .paths
        .values()
        .flat_map(|item| item.operations.values())
        .filter_map(|operation| operation.operation_id.clone())
        .collect();
    let mut count = 0;
    for route in routes.iter() {
        let methods = openapi_methods(route, options.include_head);
        for path in openapi_paths(route)
            .into_iter()
            .filter(|path| options.includes(path))
        {
            for &method in &methods {
                let previous_id = match updated.operation_mut(method, &path) {
                    Some(_) if !options.overwrite_existing => continue,
                    Some(previous) => previous.operation_id.as_deref(),
                    None => None,
                };
                let id =
                    previous_id.map_or_else(|| operation_id(&mut used_ids, method, &path), str::to_owned);
                let mut operation = route_operation(&path).operation_id(id);
                if let Some(tag) = &options.default_tag {
                    operation = operation.tag(tag.clone());
                }
                updated.insert_operation(method, &path, operation);
                count += 1;
            }
        }
    }
    updated.validate()?;
    *doc = updated;
    Ok(count)
}

impl OpenApiDocument {
    /// Import routes from a Laravel application. See [`import_routes`] for an example.
    pub fn import_laravel_routes(
        &mut self,
        routes: &RouteTable,
        options: &RouteImportOptions,
    ) -> Result<usize, OpenApiError> {
        import_routes(self, routes, options)
    }
}

/// Validate a document and build an HTTP response containing its compact JSON.
///
/// ```
/// use laravel_rust_openapi_builder::{OpenApiDocument, laravel::openapi_response};
/// let response = openapi_response(&OpenApiDocument::new("Library", "1.0"))?;
/// assert_eq!(response.status().as_u16(), 200);
/// # Ok::<(), laravel_rust_openapi_builder::OpenApiError>(())
/// ```
pub fn openapi_response(doc: &OpenApiDocument) -> Result<Response, OpenApiError> {
    Ok(rendered_response(Bytes::from(doc.to_json()?)))
}

/// Validate and serialize a document once, then register a GET route serving the resulting JSON.
///
/// ```
/// use laravel::routing::Router;
/// use laravel_rust_openapi_builder::{OpenApiDocument, laravel::serve_openapi_json};
/// let mut router = Router::default();
/// serve_openapi_json(&mut router, "/openapi.json", &OpenApiDocument::new("Library", "1.0"))?;
/// # Ok::<(), laravel_rust_openapi_builder::OpenApiError>(())
/// ```
pub fn serve_openapi_json(
    router: &mut Router,
    path: &str,
    doc: &OpenApiDocument,
) -> Result<(), OpenApiError> {
    let bytes = Bytes::from(doc.to_json()?);
    router.get(path, move || {
        let bytes = bytes.clone();
        async move { rendered_response(bytes) }
    });
    Ok(())
}

fn rendered_response(bytes: Bytes) -> Response {
    Response::new(bytes)
        .with_header(header::CONTENT_TYPE, OPENAPI_JSON_CONTENT_TYPE)
        .with_header(header::CACHE_CONTROL, "public, max-age=300")
}

fn normalize_prefix(prefix: &str) -> String {
    format!("/{}", prefix.trim_matches('/'))
}

fn matches_prefix(path: &str, prefix: &str) -> bool {
    prefix == "/"
        || path == prefix
        || path
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with('/'))
}

fn openapi_methods(route: &RouteInfo, include_head: bool) -> Vec<HttpMethod> {
    use HttpMethod::{Delete, Get, Head, Options, Patch, Post, Put};

    let methods = if route.methods.iter().any(|method| method == "ANY") {
        // Laravel Router::any covers these seven methods.
        vec![Get, Head, Post, Put, Patch, Delete, Options]
    } else {
        route
            .methods
            .iter()
            .filter_map(|method| method.parse().ok())
            .collect()
    };
    let skip_head = !include_head && methods.contains(&Get);
    methods
        .into_iter()
        .filter(|&method| !skip_head || method != Head)
        .collect()
}

fn openapi_paths(route: &RouteInfo) -> Vec<String> {
    let uri = route.uri.trim_matches('/');
    // Laravel lists a fallback with a synthetic trailing {fallback} segment and GET + HEAD.
    if route.methods == ["GET", "HEAD"] && uri.rsplit('/').next() == Some("{fallback}") {
        return Vec::new();
    }
    if uri.is_empty() {
        return vec!["/".to_owned()];
    }
    let mut paths = Vec::new();
    let mut path = String::new();
    let mut optional_tail = false;
    for segment in uri.split('/') {
        let Some((segment, optional)) = translate_segment(segment) else {
            return Vec::new();
        };
        if optional {
            paths.push(if path.is_empty() {
                "/".to_owned()
            } else {
                path.clone()
            });
            optional_tail = true;
        } else if optional_tail {
            return Vec::new();
        }
        path.push('/');
        path.push_str(&segment);
    }
    paths.push(if path.is_empty() { "/".to_owned() } else { path });
    paths
        .into_iter()
        .filter(|path| path_parameters(path).is_ok())
        .collect()
}

fn translate_segment(segment: &str) -> Option<(String, bool)> {
    if segment.starts_with(['*', ':']) {
        return None;
    }
    let mut text = String::new();
    let mut chars = segment.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if matches!(ch, '{' | '}') && chars.next_if(|&(_, next)| ch == next).is_some() {
            text.push(ch);
        } else if ch == '{' {
            let placeholder = segment[index + 1..].strip_suffix('}')?;
            let optional = placeholder.ends_with('?');
            let name = placeholder.strip_suffix('?').unwrap_or(placeholder);
            let name = name.split_once(':').map_or(name, |(name, _)| name);
            if name.is_empty() || name.contains(['*', '{', '}', '?']) || optional && !text.is_empty() {
                return None;
            }
            return Some((format!("{}{{{name}}}", encode_static_text(&text)), optional));
        } else if ch == '}' {
            return None;
        } else {
            text.push(ch);
        }
    }
    Some((encode_static_text(&text), false))
}

fn encode_static_text(text: &str) -> String {
    let mut encoded = String::new();
    for byte in text.bytes() {
        if byte <= b' ' || byte >= 0x7f || b"\"#<>?^`{}".contains(&byte) {
            let _ = write!(encoded, "%{byte:02X}");
        } else {
            encoded.push(char::from(byte));
        }
    }
    encoded
}

fn operation_id(used: &mut BTreeSet<String>, method: HttpMethod, path: &str) -> String {
    let mut id = method.as_str().to_owned();
    for part in path
        .split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
    {
        id.push('_');
        id.push_str(part);
    }
    if used.insert(id.clone()) {
        return id;
    }
    let mut suffix = 2;
    loop {
        let candidate = format!("{id}_{suffix}");
        if used.insert(candidate.clone()) {
            return candidate;
        }
        suffix += 1;
    }
}
