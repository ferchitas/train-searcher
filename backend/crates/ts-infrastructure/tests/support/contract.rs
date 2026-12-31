//! Contract checks (R13): validates JSON bodies against `contracts/openapi.yaml`.

use std::sync::OnceLock;

use serde_json::{Value, json};

fn components() -> &'static Value {
    static COMPONENTS: OnceLock<Value> = OnceLock::new();
    COMPONENTS.get_or_init(|| {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../contracts/openapi.yaml"
        );
        let text = std::fs::read_to_string(path).expect("contract readable");
        let document: Value = serde_norway::from_str(&text).expect("contract is valid YAML");
        document["components"].clone()
    })
}

/// Panics unless `body` matches `#/components/schemas/{schema}`.
pub fn assert_matches_schema(schema: &str, body: &Value) {
    let root = json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$ref": format!("#/components/schemas/{schema}"),
        "components": components(),
    });
    let validator = jsonschema::validator_for(&root).expect("schema compiles");
    let errors: Vec<String> = validator.iter_errors(body).map(|e| e.to_string()).collect();
    assert!(
        errors.is_empty(),
        "{body} does not match {schema}: {errors:?}"
    );
}
