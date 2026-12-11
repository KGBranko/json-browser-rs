use super::*;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
}

pub(super) fn validate(
    label: &str,
    value: &Expr,
    options: Option<&[SelectOption]>,
    context: &ValidationContext<'_>,
    path: &str,
) -> Result<(), Error> {
    let valid_text =
        |s: &str| !s.trim().is_empty() && s.len() <= 256 && s.chars().all(is_input_character);
    if !valid_text(label) {
        return Err(Error(format!(
            "{path}.label: expected nonempty single-line text, at most 256 bytes"
        )));
    }
    if let Some(options) = options {
        let mut values = HashSet::new();
        if options.is_empty()
            || options.len() > 64
            || options
                .iter()
                .any(|o| !valid_text(&o.label) || !valid_text(&o.value) || !values.insert(&o.value))
        {
            return Err(Error(format!(
                "{path}.options: expected 1–64 unique values with nonempty single-line labels/values, at most 256 bytes each"
            )));
        }
    }
    let current = match value {
        Expr::State(key) => context.state.get(key),
        Expr::Item(field) if context.item.is_some_and(|item| field != &item.key) => {
            context.item_value(field)
        }
        _ => None,
    };
    if !current.is_some_and(|v| {
        if let Some(options) = options {
            v.as_str()
                .is_some_and(|s| options.iter().any(|o| o.value == s))
        } else {
            v.is_boolean()
        }
    }) {
        return Err(Error(format!(
            "{path}.value: expected a direct mutable {} binding{}",
            if options.is_some() {
                "string"
            } else {
                "boolean"
            },
            if options.is_some() {
                " whose value is listed in options"
            } else {
                ""
            }
        )));
    }
    Ok(())
}

impl Node {
    pub(super) fn validate_text_value(&self, value: &Value) -> Result<(), Error> {
        if matches!(self, Self::Input { numeric: true, .. }) {
            return validate_number(value);
        }
        let valid = if matches!(self, Self::Textarea { .. }) {
            is_textarea_character
        } else {
            is_input_character
        };
        if !value.as_str().is_some_and(|s| s.chars().all(valid)) {
            return Err(Error(
                "expected a string without control characters except LF in textarea".into(),
            ));
        }
        Ok(())
    }
    pub fn validate_control_state(&self, key: &str, value: &Value) -> Result<(), Error> {
        match self {
            Self::Input {
                value: Expr::State(bound),
                ..
            }
            | Self::Textarea {
                value: Expr::State(bound),
                ..
            } if bound == key => {
                self.validate_text_value(value)?;
            }
            Self::Select {
                value: Expr::State(bound),
                options,
                ..
            } if bound == key => {
                if !value
                    .as_str()
                    .is_some_and(|v| options.iter().any(|o| o.value == v))
                {
                    return Err(Error(format!(
                        "select state.{key}: value must be listed in options"
                    )));
                }
            }
            Self::Container { children, .. } => {
                for child in children {
                    child.validate_control_state(key, value)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    /// Preflight incoming records against control constraints, including empty repeats.
    /// Append payloads gain constraints only when instantiated.
    pub fn validate_control_items(&self, records: &[Value]) -> Result<(), Error> {
        match self {
            Self::Input {
                value: Expr::Item(field),
                ..
            }
            | Self::Textarea {
                value: Expr::Item(field),
                ..
            } => {
                for row in records {
                    self.validate_text_value(row.get(field).unwrap_or(&Value::Null))?;
                }
            }
            Self::Select {
                value: Expr::Item(field),
                options,
                ..
            } => {
                if records.iter().any(|row| {
                    !row.get(field)
                        .and_then(Value::as_str)
                        .is_some_and(|v| options.iter().any(|o| o.value == v))
                }) {
                    return Err(Error(format!(
                        "select item.{field}: value must be listed in options"
                    )));
                }
            }
            Self::Container { children, .. } => {
                for child in children {
                    child.validate_control_items(records)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

pub fn validate_number(value: &Value) -> Result<(), Error> {
    if value.is_u64() {
        Ok(())
    } else {
        Err(Error(
            "number: expected a nonnegative whole JSON number within the u64 range".into(),
        ))
    }
}
