use std::collections::HashMap;

fn validate_and_insert(
    args_hash_map: &mut HashMap<String, String>,
    key_name: String,
    key_value: String,
) -> Result<(), String> {
    const ALLOWED_ARGUMENTS: [&str; 1] = ["map"];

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
