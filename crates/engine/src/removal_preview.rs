use super::{Action, Engine, ItemContext, Value};

#[derive(Debug, PartialEq, Eq)]
pub struct PreviewItem {
    key: String,
    pub position: usize,
    pub label: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct RemovalPreview {
    pub total: usize,
    pub items: Vec<PreviewItem>,
    pub(super) label_field: String,
}

pub(super) fn matching_field<'a>(field: &'a str, value: &'a Value) -> impl Fn(&Value) -> bool + 'a {
    move |row| &row[field] == value
}

impl Engine {
    pub(super) fn preview_removal(
        &self,
        action: &Action,
        label: Option<&str>,
        item: Option<&ItemContext>,
    ) -> Option<RemovalPreview> {
        let Action::RemoveBy {
            collection,
            field,
            value,
        } = action
        else {
            return None;
        };
        let key_field = &self.schemas[collection].key;
        let label_field = label.unwrap_or(key_field);
        let rows = self.state[collection].as_array().unwrap();
        let value = self.evaluate_value(value, item).0;
        let matches = matching_field(field, &value);
        let items = rows
            .iter()
            .enumerate()
            .filter(|(_, row)| matches(row))
            .map(|(index, row)| {
                let key = row[key_field].as_str().unwrap();
                let label = row[label_field].as_str().unwrap();
                PreviewItem {
                    key: key.to_owned(),
                    position: index + 1,
                    label: if label.trim().is_empty() { key } else { label }.to_owned(),
                }
            })
            .collect();
        Some(RemovalPreview {
            total: rows.len(),
            items,
            label_field: label_field.to_owned(),
        })
    }
}
