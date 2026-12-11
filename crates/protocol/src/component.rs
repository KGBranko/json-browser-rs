use super::*;

/// Experimental semantic event. It conveys no state path or executable authority.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ComponentEvent {
    ToggleCompleted,
}

impl Node {
    /// Only a trusted host mount may introduce live component event sources.
    /// Append payloads and repeat templates never inherit that authorization.
    pub fn validate_component_events(&self, allowed: bool) -> Result<(), Error> {
        match self {
            Self::Button { on_click, .. } => match on_click.underlying() {
                Action::Ex2Emit { .. } | Action::PilotEmit if !allowed => {
                    return Err(Error("ex2emit: requires a host-mounted component".into()));
                }
                Action::Append { node, .. } => node.validate_component_events(false)?,
                _ => {}
            },
            Self::Container { children, .. } => {
                for child in children {
                    child.validate_component_events(allowed)?;
                }
            }
            Self::Repeat { template, .. } => template.validate_component_events(false)?,
            _ => {}
        }
        Ok(())
    }
}
