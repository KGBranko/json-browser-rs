use super::*;
use std::collections::{BTreeMap, HashMap};

/// Scalar defaults declare a fixed record schema, even for an empty initial array.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Collection {
    pub key: String,
    pub fields: Map<String, Value>,
    #[serde(default, rename = "restoreDefaults")]
    pub restore_defaults: Vec<String>,
}

impl Collection {
    pub fn validate(&self, value: &Value, path: &str) -> Result<(), Error> {
        if self.key.is_empty() || self.fields.contains_key(&self.key) {
            return Err(Error(format!(
                "{path}: key must be nonempty and separate from fields"
            )));
        }
        for (field, value) in &self.fields {
            if field.is_empty() || !same_scalar_type(value, value) || invalid_string(value) {
                return Err(Error(format!(
                    "{path}.{field}: expected a scalar default; only LF control characters are allowed"
                )));
            }
        }
        let mut defaults = HashSet::new();
        if self
            .restore_defaults
            .iter()
            .any(|field| !self.fields.contains_key(field) || !defaults.insert(field))
        {
            return Err(Error(format!(
                "{path}.restoreDefaults: expected unique declared fields"
            )));
        }
        let records = value
            .as_array()
            .ok_or_else(|| Error(format!("{path}: expected a record array")))?;
        let mut keys = HashSet::new();
        for (index, record) in records.iter().enumerate() {
            let record_path = format!("{path}[{index}]");
            let record = record
                .as_object()
                .ok_or_else(|| Error(format!("{record_path}: expected a flat record")))?;
            let key = record
                .get(&self.key)
                .and_then(Value::as_str)
                .filter(|key| !key.is_empty());
            if key.is_none()
                || !keys.insert(key.unwrap())
                || key.unwrap().chars().any(|c| !is_input_character(c))
            {
                return Err(Error(format!(
                    "{record_path}.{}: expected a unique nonempty string key",
                    self.key
                )));
            }
            if record.len() != self.fields.len() + 1 {
                return Err(Error(format!(
                    "{record_path}: record fields must match the declared schema"
                )));
            }
            for (field, expected) in &self.fields {
                if !record
                    .get(field)
                    .is_some_and(|v| same_scalar_type(v, expected) && !invalid_string(v))
                {
                    return Err(Error(format!(
                        "{record_path}.{field}: expected the declared scalar type; only LF control characters are allowed"
                    )));
                }
            }
        }
        Ok(())
    }
}

pub fn invalid_string(value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|text| text.chars().any(|c| !is_textarea_character(c)))
}

#[derive(Clone, Copy)]
pub struct ValidationContext<'a> {
    pub state: &'a Map<String, Value>,
    pub collections: Option<&'a HashMap<String, Collection>>,
    pub item: Option<&'a Collection>,
}
impl<'a> ValidationContext<'a> {
    pub fn scalar(state: &'a Map<String, Value>) -> Self {
        Self {
            state,
            collections: None,
            item: None,
        }
    }
    pub fn new(
        state: &'a Map<String, Value>,
        collections: &'a HashMap<String, Collection>,
    ) -> Self {
        Self {
            state,
            collections: Some(collections),
            item: None,
        }
    }
    pub fn collection(&self, name: &str, path: &str) -> Result<&'a Collection, Error> {
        self.collections
            .and_then(|c| c.get(name))
            .ok_or_else(|| Error(format!("{path}: unknown collection {name:?}")))
    }
    pub fn item_value(&self, field: &str) -> Option<&'a Value> {
        self.item.and_then(|item| {
            if field == item.key {
                Some(&STRING_TYPE)
            } else {
                item.fields.get(field)
            }
        })
    }
}
static STRING_TYPE: Value = Value::String(String::new());

pub fn validate_item_write(
    value: Option<&Expr>,
    field: &str,
    context: &ValidationContext<'_>,
    path: &str,
) -> Result<(), Error> {
    let item = context
        .item
        .ok_or_else(|| Error(format!("{path}: requires a repeat item")))?;
    let expected = item.fields.get(field).ok_or_else(|| {
        Error(format!(
            "{path}.path: unknown field or immutable item key {field:?}"
        ))
    })?;
    if let Some(value) = value {
        validate_expr(value, &format!("{path}.value"), context)?;
        if !value.matches_type(context, expected) {
            return Err(Error(format!(
                "{path}.value: must preserve the item field type"
            )));
        }
    } else if !expected.is_boolean() {
        return Err(Error(format!(
            "{path}.path: toggleitem requires a boolean field"
        )));
    }
    Ok(())
}

pub fn validate_insert(
    name: &str,
    values: &BTreeMap<String, Expr>,
    context: &ValidationContext<'_>,
    path: &str,
) -> Result<(), Error> {
    let collection = context.collection(name, path)?;
    for (field, expr) in values {
        let expected = collection.fields.get(field).ok_or_else(|| {
            Error(format!(
                "{path}.value.{field}: unknown field or immutable key"
            ))
        })?;
        validate_expr(expr, &format!("{path}.value.{field}"), context)?;
        if !expr.matches_type(context, expected) {
            return Err(Error(format!(
                "{path}.value.{field}: must match declared scalar type"
            )));
        }
    }
    Ok(())
}
