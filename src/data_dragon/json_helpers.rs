use serde_json::Value;

// TODO I probably didn't need to implement this myself but whatever
pub fn get_type_of_value(val: &Value) -> String {
    match val {
        Value::Null => "null",
        Value::Bool(_) => "bool",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
    .to_string()
}
