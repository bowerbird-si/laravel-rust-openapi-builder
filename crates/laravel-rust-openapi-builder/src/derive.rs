use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde_json::Value;

use crate::validation::{
    component_pointer, decode_fragment, encode_fragment, escape_token, object_children_mut,
    valid_component_name,
};
use crate::{OpenApiDocument, OpenApiError};

impl OpenApiDocument {
    /// Register a Draft 2020-12 schema and its definitions, returning the assigned component name.
    ///
    /// The type's schema name is used as the base name. Suffixes are allocated deterministically
    /// when a name is in use, including on repeated registration. Schemas declaring their
    /// own resource base with `$id` keep their local definitions and references.
    ///
    /// ```
    /// use laravel_rust_openapi_builder::{OpenApiDocument, SchemaRef};
    /// let mut doc = OpenApiDocument::new("Library", "1.0");
    /// let name = doc.register_schema::<Vec<String>>()?;
    /// let reference = SchemaRef::ref_to(name);
    /// # Ok::<(), laravel_rust_openapi_builder::OpenApiError>(())
    /// ```
    pub fn register_schema<T: JsonSchema + ?Sized>(&mut self) -> Result<String, OpenApiError> {
        self.register_schema_named::<T>(component_name(&T::schema_name()))
    }

    /// Register a schema under a caller-supplied base name.
    ///
    /// Returns the assigned name, which may have a numeric suffix if the base name is in use.
    /// Use the returned name when building references.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::OpenApiDocument;
    /// let mut doc = OpenApiDocument::new("Library", "1.0");
    /// assert_eq!(doc.register_schema_named::<u64>("BookId")?, "BookId");
    /// # Ok::<(), laravel_rust_openapi_builder::OpenApiError>(())
    /// ```
    pub fn register_schema_named<T: JsonSchema + ?Sized>(
        &mut self,
        name: impl Into<String>,
    ) -> Result<String, OpenApiError> {
        let name = name.into();
        if !valid_component_name(&name) {
            return Err(OpenApiError::InvalidComponentName(name));
        }
        let mut root = SchemaSettings::draft2020_12()
            .into_generator()
            .into_root_schema_for::<T>()
            .to_value();

        let mut used: BTreeSet<_> = self.components.schemas.keys().cloned().collect();
        let name = allocate_name(&mut used, name);
        let mut definitions = BTreeMap::new();
        extract_definitions(&mut root, "", &mut definitions);

        let mut locations = BTreeMap::from([(String::new(), name.clone())]);
        for (pointer, (base, _)) in &definitions {
            locations.insert(pointer.clone(), allocate_name(&mut used, component_name(base)));
        }

        rewrite_references(&mut root, &locations);
        for (pointer, (_, mut schema)) in definitions {
            rewrite_references(&mut schema, &locations);
            if let Some(component) = locations.get(&pointer) {
                self.components.schemas.insert(component.clone(), schema);
            }
        }
        self.components.schemas.insert(name.clone(), root);
        Ok(name)
    }

    /// Register a schema and return the document for further building.
    ///
    /// ```
    /// # use laravel_rust_openapi_builder::OpenApiDocument;
    /// let doc = OpenApiDocument::new("Library", "1.0").with_schema::<String>()?;
    /// # Ok::<(), laravel_rust_openapi_builder::OpenApiError>(())
    /// ```
    pub fn with_schema<T: JsonSchema + ?Sized>(mut self) -> Result<Self, OpenApiError> {
        self.register_schema::<T>()?;
        Ok(self)
    }
}

fn component_name(name: &str) -> String {
    if name.is_empty() {
        return "Schema".to_owned();
    }
    name.chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_') {
                ch
            } else {
                '_'
            }
        })
        .collect()
}

fn allocate_name(used: &mut BTreeSet<String>, base: String) -> String {
    if used.insert(base.clone()) {
        return base;
    }
    let mut suffix = 2;
    loop {
        let candidate = format!("{base}_{suffix}");
        if used.insert(candidate.clone()) {
            return candidate;
        }
        suffix += 1;
    }
}

fn extract_definitions(
    value: &mut Value,
    pointer: &str,
    definitions: &mut BTreeMap<String, (String, Value)>,
) {
    let Some(schema) = value.as_object_mut() else {
        return;
    };
    // Embedded resources have their own reference base, dialect, and definitions.
    if schema.contains_key("$id") {
        return;
    }
    schema.remove("$schema");
    if let Some(Value::Object(entries)) = schema.remove("$defs") {
        for (name, mut definition) in entries {
            let location = format!("{pointer}/$defs/{}", escape_token(&name));
            extract_definitions(&mut definition, &location, definitions);
            definitions.insert(location, (name, definition));
        }
    }

    object_children_mut(schema, |child, suffix| {
        extract_definitions(child, &format!("{pointer}{suffix}"), definitions);
    });
}

fn rewrite_references(value: &mut Value, locations: &BTreeMap<String, String>) {
    let Some(schema) = value.as_object_mut() else {
        return;
    };
    if schema.contains_key("$id") {
        return;
    }
    for keyword in ["$ref", "$dynamicRef"] {
        if let Some(reference) = schema.get_mut(keyword)
            && let Some(fragment) = reference
                .as_str()
                .and_then(|reference| reference.strip_prefix('#'))
            && let Some(pointer) = decode_fragment(fragment)
            && let Some(rewritten) = relocated_pointer(&pointer, locations)
        {
            *reference = Value::String(rewritten);
        }
    }
    object_children_mut(schema, |child, _| rewrite_references(child, locations));
}

fn relocated_pointer(pointer: &str, locations: &BTreeMap<String, String>) -> Option<String> {
    if (!pointer.is_empty() && !pointer.starts_with('/')) || pointer.starts_with("/components/schemas/") {
        return None;
    }

    let mut target = pointer;
    loop {
        if let Some(component) = locations.get(target) {
            let suffix = &pointer[target.len()..];
            return Some(format!(
                "{}{}",
                component_pointer(component),
                encode_fragment(suffix)
            ));
        }
        target = &target[..target.rfind('/')?];
    }
}
