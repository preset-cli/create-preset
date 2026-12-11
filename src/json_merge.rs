use jsonc_parser::{
    cst::{CstInputValue, CstObject, CstRootNode},
    ParseOptions,
};
use serde_json::Value;

fn input(value: &Value) -> CstInputValue {
    match value {
        Value::Null => CstInputValue::Null,
        Value::Bool(value) => (*value).into(),
        Value::String(value) => value.clone().into(),
        Value::Number(value) => CstInputValue::Number(value.to_string()),
        Value::Array(values) => CstInputValue::Array(values.iter().map(input).collect()),
        Value::Object(values) => CstInputValue::Object(
            values
                .iter()
                .map(|(key, value)| (key.clone(), input(value)))
                .collect(),
        ),
    }
}

fn overlay(target: &CstObject, incoming: &serde_json::Map<String, Value>) {
    for (key, value) in incoming {
        if let Some(prop) = target.get(key) {
            if let (Some(object), Some(child)) = (prop.object_value(), value.as_object()) {
                overlay(&object, child);
            } else if prop.value().and_then(|node| node.to_serde_value()).as_ref() != Some(value) {
                prop.set_value(input(value));
            }
        } else {
            target.append(key, input(value));
        }
    }
}

pub fn merged(original: &str, preset: &str) -> Option<String> {
    let options = ParseOptions {
        allow_comments: true,
        allow_trailing_commas: true,
        allow_loose_object_property_names: false,
        allow_missing_commas: false,
        allow_single_quoted_strings: false,
        allow_hexadecimal_numbers: false,
        allow_unary_plus_numbers: false,
        allow_bare_decimal_point_numbers: false,
        allow_non_finite_numbers: false,
        allow_extended_string_escapes: false,
    };
    let bom = if original.starts_with('\u{feff}') {
        "\u{feff}"
    } else {
        ""
    };
    let root = CstRootNode::parse(original.trim_start_matches('\u{feff}'), &options).ok()?;
    let incoming = CstRootNode::parse(preset.trim_start_matches('\u{feff}'), &options)
        .ok()?
        .to_serde_value()?;
    overlay(&root.object_value()?, incoming.as_object()?);
    Some(format!("{bom}{root}"))
}

#[cfg(test)]
mod tests {
    use super::merged;

    #[test]
    fn preserves_destination_comments_and_merges_nested_objects_idempotently() {
        let before = "\u{feff}{\n// local\n\"editor\": {\"keep\": true, \"formatter\": \"old\"}, \"list\": [2],\n}";
        let preset = r#"{"editor":{"formatter":"oxc"},"list":[1],"new":null}"#;
        let result = merged(before, preset).unwrap();
        assert!(result.starts_with("\u{feff}{\n// local"));
        let tree = jsonc_parser::cst::CstRootNode::parse(
            result.trim_start_matches('\u{feff}'),
            &Default::default(),
        )
        .unwrap();
        assert_eq!(
            tree.to_serde_value().unwrap(),
            serde_json::json!({"editor":{"keep":true,"formatter":"oxc"},"list":[1],"new":null})
        );
        assert_eq!(merged(&result, preset).unwrap(), result);
    }

    #[test]
    fn requires_valid_jsonc_objects() {
        for invalid in ["[]", "true", "{broken", "{\"missing\":1 \"comma\":2}"] {
            assert!(merged(invalid, "{}").is_none());
            assert!(merged("{}", invalid).is_none());
        }
    }
}
