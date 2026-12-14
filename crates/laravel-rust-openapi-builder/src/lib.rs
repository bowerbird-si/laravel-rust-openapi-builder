//! OpenAPI 3.1 document builder with JSON Schema derivation and Laravel for Rust route introspection.
//!
//! ```
//! use laravel_rust_openapi_builder::{HttpMethod, OpenApiDocument};
//!
//! let doc = OpenApiDocument::new("Library", "1.0")
//!     .route(HttpMethod::Get, "/books/{id}", "Books", "Find a book");
//! assert!(doc.to_json()?.contains(r#""openapi":"3.1.0""#));
//! # Ok::<(), laravel_rust_openapi_builder::OpenApiError>(())
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod document;
mod model;
mod validation;

#[cfg(feature = "schemars")]
mod derive;
#[cfg(feature = "laravel")]
pub mod laravel;

pub use document::{Components, OpenApiDocument, PathItem};
pub use model::{
    Contact, HeaderObject, HttpMethod, License, MediaTypeObject, OpenApiInfo, Operation, Parameter,
    ParameterLocation, RequestBody, ResponseObject, SchemaRef, SecurityRequirement, SecurityScheme, Server,
    Tag,
};
pub use validation::OpenApiError;

#[cfg(feature = "laravel")]
pub use laravel::OPENAPI_JSON_CONTENT_TYPE;
#[cfg(feature = "schemars")]
pub use schemars::JsonSchema;

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_openapi_builder::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
