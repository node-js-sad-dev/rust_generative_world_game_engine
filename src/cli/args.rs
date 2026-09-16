use std::collections::HashMap;

fn validate_and_insert(
    args_hash_map: &mut HashMap<String, String>,
    key_name: String,
    key_value: String,
) -> Result<(), String> {
    const ALLOWED_ARGUMENTS: [&str; 2] = ["map", "seed"];

    if !ALLOWED_ARGUMENTS.contains(&key_name.as_str()) {
        return Err(format!(
            "Unknown option '--{key_name}'. Expected --map <path>."
        ));
    }

    if args_hash_map.contains_key(&key_name) {
        return Err(format!(
            "Option '--{key_name}' was specified more than once."
        ));
    }

    if key_value.is_empty() {
        return Err(format!("Option '--{key_name}' requires a non-empty value."));
    }

    args_hash_map.insert(key_name, key_value);

    Ok(())
}

pub(super) fn parse_args(args: Vec<String>) -> Result<HashMap<String, String>, String> {
    let mut result = HashMap::new();
    let mut pending_key: Option<String> = None;

    for arg in args {
        if let Some(key_value) = arg.strip_prefix("--") {
            if let Some(previous_key) = pending_key.take() {
                return Err(format!("Option '--{previous_key}' requires a value."));
            }

            if let Some((key, value)) = key_value.split_once('=') {
                if key.is_empty() {
                    return Err("Option name cannot be empty.".to_string());
                }

                validate_and_insert(&mut result, key.to_string(), value.to_string())?;
            } else {
                if key_value.is_empty() {
                    return Err("Option name cannot be empty.".to_string());
                }

                pending_key = Some(key_value.to_string());
            }

            continue;
        }

        if let Some(key) = pending_key.take() {
            validate_and_insert(&mut result, key, arg)?;
        } else {
            return Err(format!("Unexpected positional argument '{arg}'."));
        }
    }

    if let Some(key) = pending_key {
        return Err(format!("Option '--{key}' requires a value."));
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| String::from(*value)).collect()
    }

    #[test]
    fn parse_args_accepts_map_with_separate_value() {
        let parsed = parse_args(strings(&["--map", "world.txt"])).expect("arguments should parse");

        assert_eq!(parsed.get("map").map(String::as_str), Some("world.txt"));
    }

    #[test]
    fn parse_args_accepts_map_with_equals_sign() {
        let parsed = parse_args(strings(&["--map=world.txt"])).expect("arguments should parse");

        assert_eq!(parsed.get("map").map(String::as_str), Some("world.txt"));
    }

    #[test]
    fn parse_args_accepts_empty_argument_list() {
        let parsed = parse_args(Vec::new()).expect("empty arguments should be valid");

        assert!(parsed.is_empty());
    }

    #[test]
    fn parse_args_rejects_unknown_option() {
        let result = parse_args(strings(&["--unknown", "42"]));

        assert!(result.is_err());
    }

    #[test]
    fn parse_args_rejects_map_without_value() {
        let result = parse_args(strings(&["--map"]));

        assert!(result.is_err());
    }

    #[test]
    fn parse_args_rejects_duplicate_map_option() {
        let result = parse_args(strings(&["--map", "first.txt", "--map", "second.txt"]));

        assert!(result.is_err());
    }

    #[test]
    fn parse_args_rejects_unexpected_positional_argument() {
        let result = parse_args(strings(&["world.txt"]));

        assert!(result.is_err());
    }
}
