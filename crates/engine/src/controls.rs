use super::*;

impl Engine {
    pub(super) fn control_dependency(value: &Expr, item: Option<&ItemContext>) -> Dependency {
        match value {
            Expr::State(key) => Dependency::State(key.clone()),
            Expr::Item(field) => item.expect("validated control scope").field(field),
            _ => unreachable!("validated direct control binding"),
        }
    }
    pub(super) fn validate_control_dependency(
        &self,
        dependency: &Dependency,
        value: &Value,
    ) -> Result<(), Error> {
        for id in self.subscribers_for(dependency) {
            let binding = &self.bindings[id];
            let kind = &self.nodes[binding.target].kind;
            if binding.property == Property::Text && kind.is_text_editable() {
                if matches!(kind, Kind::Number(_)) {
                    json_browser_protocol::validate_number(value)?;
                    continue;
                }
                let valid = if matches!(kind, Kind::Textarea(_)) {
                    json_browser_protocol::is_textarea_character
                } else {
                    json_browser_protocol::is_input_character
                };
                if !value.as_str().is_some_and(|s| s.chars().all(valid)) {
                    return Err(Error(
                        "input values must contain no control characters except LF in textarea"
                            .into(),
                    ));
                }
            }
            if binding.property == Property::Value
                && let Kind::Select { options, .. } = &self.nodes[binding.target].kind
                && !value
                    .as_str()
                    .is_some_and(|v| options.iter().any(|o| o.value == v))
            {
                return Err(Error("select: value must be listed in options".into()));
            }
        }
        Ok(())
    }
    pub(super) fn write_control(
        &mut self,
        dependency: Dependency,
        value: Value,
    ) -> Result<MutationResult, Error> {
        match dependency {
            Dependency::State(key) => self.write_state(&key, value),
            Dependency::Item {
                collection,
                key,
                field,
            } => self.write_item(&collection, &key, &field, value),
            Dependency::Collection(_) => unreachable!("control scalar binding"),
        }
    }
    pub(super) fn toggle_checkbox(&mut self, id: NodeId) -> Result<MutationResult, Error> {
        let node = &self.nodes[id];
        if !self.is_interactive(id) {
            return Ok(MutationResult::default());
        }
        let Kind::Checkbox(binding) = &node.kind else {
            unreachable!()
        };
        self.write_control(
            binding.clone(),
            Value::Bool(node.value.as_deref() != Some("true")),
        )
    }
    pub fn select_value(&mut self, id: NodeId, value: &str) -> Result<MutationResult, Error> {
        let node = self
            .nodes
            .get(id)
            .ok_or_else(|| Error("select: unknown node".into()))?;
        let Kind::Select {
            binding, options, ..
        } = &node.kind
        else {
            return Err(Error("select: expected a select node".into()));
        };
        if !self.is_interactive(id) {
            return Ok(MutationResult::default());
        }
        if !options.iter().any(|o| o.value == value) {
            return Err(Error("select: value must be listed in options".into()));
        }
        self.write_control(binding.clone(), Value::String(value.into()))
    }
}
