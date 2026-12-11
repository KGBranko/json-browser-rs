use super::*;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum RequestMethod {
    Get,
    Post,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequestAction {
    pub method: RequestMethod,
    pub url: String,
    pub body: Option<Value>,
    pub response: BTreeMap<String, String>,
    pub loading: String,
    pub error: String,
}

impl RequestAction {
    pub fn validate(&self, context: &ValidationContext<'_>, path: &str) -> Result<(), Error> {
        if self.url.len() > 4096 {
            return Err(Error(format!("{path}.url: exceeds 4096 bytes")));
        }
        validate_navigation_path(&self.url).map_err(|e| Error(format!("{path}.url: {e}")))?;
        if self.method == RequestMethod::Get && self.body.is_some() {
            return Err(Error(format!("{path}.body: GET bodies are unsupported")));
        }
        if !context
            .state
            .get(&self.loading)
            .is_some_and(Value::is_boolean)
            || !context.state.get(&self.error).is_some_and(Value::is_string)
            || self.loading == self.error
        {
            return Err(Error(format!(
                "{path}: loading/error must name distinct existing boolean/string state keys"
            )));
        }
        if self.response.len() > 64 {
            return Err(Error(format!("{path}.response: at most 64 destinations")));
        }
        for (destination, field) in &self.response {
            if !context.state.contains_key(destination)
                || field.is_empty()
                || destination == &self.loading
                || destination == &self.error
            {
                return Err(Error(format!(
                    "{path}.response.{destination}: expected an existing data state key and nonempty response field, separate from feedback"
                )));
            }
        }
        if let Some(body) = &self.body {
            validate_body(body, context.state, 0)
                .map_err(|e| Error(format!("{path}.body: {e}")))?;
        }
        Ok(())
    }
}

fn validate_body(value: &Value, state: &Map<String, Value>, depth: usize) -> Result<(), Error> {
    if depth > 64 {
        return Err(Error("JSON body nesting exceeds 64".into()));
    }
    match value {
        Value::Object(object) if object.len() == 1 && object.contains_key("state") => {
            if !object["state"]
                .as_str()
                .is_some_and(|key| state.contains_key(key))
            {
                return Err(Error(
                    "state reference must name an existing state key".into(),
                ));
            }
        }
        Value::Object(object) => {
            for value in object.values() {
                validate_body(value, state, depth + 1)?;
            }
        }
        Value::Array(array) => {
            for value in array {
                validate_body(value, state, depth + 1)?;
            }
        }
        _ => {}
    }
    Ok(())
}
