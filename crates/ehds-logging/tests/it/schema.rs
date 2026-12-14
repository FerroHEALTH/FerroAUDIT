// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The schema of a map declaration, as a product's configuration reference
//! reads it: the word `none` or a non-empty list of categories, held by a
//! JSON Schema 2020-12 validator, and the schema of the regulatory metadata
//! a deployment declares.

use ehds_logging::map::{Declared, NONE};
use serde_json::json;

fn validator() -> jsonschema::Validator {
    jsonschema::draft202012::new(schemars::schema_for!(Declared).as_value())
        .expect("the schema compiles")
}

#[test]
fn none_and_a_list_of_categories_are_valid() {
    let validator = validator();
    for valid in [json!(NONE), json!(["P1", "urn:oid:1.2|X"])] {
        assert!(validator.is_valid(&valid), "{valid} is refused");
    }
}

#[test]
fn an_empty_list_and_another_word_are_refused() {
    let validator = validator();
    for invalid in [json!([]), json!("other"), json!([1])] {
        assert!(!validator.is_valid(&invalid), "{invalid} is accepted");
    }
}

#[test]
fn every_value_the_schema_admits_is_one_serde_reads() {
    for valid in [json!(NONE), json!(["P1"])] {
        let declared: Declared = serde_json::from_value(valid.clone()).expect("serde reads it");
        assert_eq!(serde_json::to_value(declared).expect("it writes"), valid);
    }
}

#[test]
fn the_schema_carries_the_description_of_the_type() {
    let schema = schemars::schema_for!(Declared);
    let description = schema
        .get("description")
        .and_then(|description| description.as_str())
        .expect("a description");
    assert!(description.contains("`none`"), "{description}");
    assert!(description.contains("`<system>|<code>`"), "{description}");
}

#[test]
#[expect(
    clippy::disallowed_types,
    reason = "the test's fixtures and wire assertions are JSON"
)]
fn the_regulatory_schema_admits_a_declaration_and_refuses_an_unknown_point() {
    use ehds_logging::regulatory::Regulatory;

    let validator = jsonschema::draft202012::new(schemars::schema_for!(Regulatory).as_value())
        .expect("the schema compiles");
    let declared = json!({
        "legal_basis": {"lawfulness": "public-task", "condition": "health-or-social-care"},
        "controllers": ["Qz7-controller-89"],
        "processors": ["Qz7-processor-90"],
    });
    assert!(validator.is_valid(&declared), "{declared} is refused");
    for refused in [
        json!({"legal_basis": {"lawfulness": "article-6-1-g"}}),
        json!({"controller": "Qz7"}),
    ] {
        assert!(!validator.is_valid(&refused), "{refused} is accepted");
    }
}

#[test]
#[expect(
    clippy::disallowed_types,
    reason = "the test's fixtures and wire assertions are JSON"
)]
fn the_label_schema_admits_a_system_and_a_code_and_refuses_anything_else() {
    use ehds_logging::label::DeclaredLabel;

    let validator = jsonschema::draft202012::new(schemars::schema_for!(DeclaredLabel).as_value())
        .expect("the schema compiles");
    let declared = json!({"system": "urn:oid:2.999.1", "code": "Qz7-label"});
    assert!(validator.is_valid(&declared), "{declared} is refused");
    let label: DeclaredLabel = serde_json::from_value(declared).expect("serde reads it");
    assert_eq!(
        (label.system.as_str(), label.code.as_str()),
        ("urn:oid:2.999.1", "Qz7-label")
    );
    for refused in [
        json!({"system": "urn:oid:2.999.1"}),
        json!({"code": "Qz7-label"}),
        json!({"system": "urn:oid:2.999.1", "code": "Qz7-label", "display": "x"}),
        json!({"system": 1, "code": "Qz7-label"}),
    ] {
        assert!(!validator.is_valid(&refused), "{refused} is accepted");
    }
}
