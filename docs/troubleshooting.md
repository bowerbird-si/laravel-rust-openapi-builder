# Troubleshooting

## `OpenApiError::MissingPathParameter` or `OpenApiError::ExtraPathParameter`

OpenAPI 3.1 requires every `{param}` segment in a path template to have a matching `Parameter::path(name, schema)` (`in: "path"`, `required: true`) on the operation or `PathItem`, and forbids `in: "path"` parameters whose name does not appear in the path template.

- Use `OpenApiDocument::route(...)` or `import_laravel_routes(...)` to populate string path parameters automatically.
- When building an `Operation` manually with `OpenApiDocument::operation(...)`, attach `Parameter::path("id", ...)` for each `{id}` placeholder.

## `OpenApiError::DanglingSchemaRef` or `OpenApiError::MissingSecurityScheme`

`validate()` checks every local `#/components/schemas/<Name>` component `$ref` (verifying it resolves to a JSON Schema object or boolean) and every security requirement name before serializing. Non-component pointers (such as manually written `#/$defs/...` or external URLs) are not resolved by `validate()`.

- Register component schemas with `.schema(name, value)` or `.register_schema::<T>()` (and use the returned name in `SchemaRef::ref_to(name)` / `ResponseObject::json_ref(desc, name)` in case a numeric suffix was assigned on a name collision).
- Register security schemes with `.security_scheme(name, scheme)` before referencing them in `.default_security(name, scopes)` or on an operation.

## Routes Ending in `/{fallback}` Are Skipped by `import_laravel_routes`

Laravel for Rust 0.5 represents registered fallback handlers in `RouteTable` as `GET` + `HEAD` routes ending in `/{fallback}`. Because `RouteInfo` reports identical metadata for fallbacks and ordinary `GET` routes ending in `/{fallback}`, `import_laravel_routes` skips both. Add any intentional `/{fallback}` endpoint manually via `OpenApiDocument::operation(...)` or rename the parameter.

## `HEAD` Operations Not Imported by Default

Laravel automatically pairs `HEAD` with every `GET` route. `RouteImportOptions` defaults `include_head` to `false` to avoid cluttering specs with duplicate `HEAD` operations. Call `.include_head(true)` on `RouteImportOptions` if you want `HEAD` operations included.
