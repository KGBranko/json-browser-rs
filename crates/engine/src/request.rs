use super::*;
use json_browser_protocol::{RequestAction, RequestMethod};
use std::io::Write;

pub const MAX_REQUEST_BYTES: usize = 2 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct ApplicationRequest {
    pub id: u64,
    pub method: RequestMethod,
    pub url: String,
    pub body: Option<Vec<u8>>,
}
pub(super) struct PendingRequest {
    request: ApplicationRequest,
    action: RequestAction,
    dispatched: bool,
}
impl Engine {
    pub(super) fn request_application(
        &mut self,
        action: RequestAction,
    ) -> Result<MutationResult, Error> {
        if self.pending_request.is_some() {
            return Err(Error(
                "request: an application request is already active".into(),
            ));
        }
        let body = action
            .body
            .as_ref()
            .map(|value| {
                let mut writer = BoundedBody(Vec::new());
                write_body(value, &self.state, &mut writer)
                    .map_err(|e| Error(format!("request.body: {e}")))?;
                Ok::<_, Error>(writer.0)
            })
            .transpose();
        let body = match body {
            Ok(body) => body,
            Err(error) => {
                return self.write_states(
                    [
                        (action.loading, Value::Bool(false)),
                        (action.error, Value::String(error.to_string())),
                    ]
                    .into_iter()
                    .collect(),
                );
            }
        };
        let id = self
            .next_request_id
            .checked_add(1)
            .ok_or_else(|| Error("request identity exhausted".into()))?;
        let changed = self.write_states(
            [
                (action.loading.clone(), Value::Bool(true)),
                (action.error.clone(), Value::String(String::new())),
            ]
            .into_iter()
            .collect(),
        )?;
        self.next_request_id = id;
        self.pending_request = Some(PendingRequest {
            request: ApplicationRequest {
                id,
                method: action.method,
                url: action.url.clone(),
                body,
            },
            action,
            dispatched: false,
        });
        Ok(changed)
    }

    pub fn take_application_request(&mut self) -> Option<ApplicationRequest> {
        let pending = self.pending_request.as_mut()?;
        if pending.dispatched {
            return None;
        }
        pending.dispatched = true;
        Some(pending.request.clone())
    }

    pub fn cancel_application_request(&mut self) {
        self.pending_request = None;
    }

    /// A bad mapping preserves all data destinations and only updates feedback.
    /// All response values and feedback are observed as one committed state.
    pub fn complete_application_request(
        &mut self,
        id: u64,
        result: Result<Value, String>,
    ) -> Result<MutationResult, Error> {
        if !self
            .pending_request
            .as_ref()
            .is_some_and(|p| p.dispatched && p.request.id == id)
        {
            return Err(Error("request: stale or unknown completion".into()));
        }
        let pending = self.pending_request.take().unwrap();
        let mapped = result.and_then(|response| {
            let object = response
                .as_object()
                .ok_or("response must be a JSON object")?;
            let mut values = Map::new();
            for (destination, field) in &pending.action.response {
                let value = object
                    .get(field)
                    .ok_or_else(|| format!("response is missing field {field:?}"))?;
                self.validate_state_write(destination, value)
                    .map_err(|e| e.to_string())?;
                values.insert(destination.clone(), value.clone());
            }
            Ok(values)
        });
        let (mut values, error) = match mapped {
            Ok(values) => (values, String::new()),
            Err(error) => (
                Map::new(),
                error
                    .chars()
                    .take(1024)
                    .map(|c| {
                        if json_browser_protocol::is_input_character(c) {
                            c
                        } else {
                            ' '
                        }
                    })
                    .collect(),
            ),
        };
        values.insert(pending.action.loading, Value::Bool(false));
        values.insert(pending.action.error, Value::String(error));
        self.write_states(values)
    }
}

struct BoundedBody(Vec<u8>);
impl Write for BoundedBody {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if bytes.len() > MAX_REQUEST_BYTES - self.0.len() {
            return Err(std::io::Error::other("JSON body exceeds 2 MiB"));
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
// Serialize references directly into the bounded writer, never cloning an
// expanded body that could multiply large collection snapshots before checking.
fn write_body(
    value: &Value,
    state: &Map<String, Value>,
    writer: &mut BoundedBody,
) -> std::io::Result<()> {
    match value {
        Value::Object(object) if object.len() == 1 && object.contains_key("state") => {
            serde_json::to_writer(writer, &state[object["state"].as_str().unwrap()])?;
        }
        Value::Object(object) => {
            writer.write_all(b"{")?;
            for (index, (key, value)) in object.iter().enumerate() {
                if index > 0 {
                    writer.write_all(b",")?;
                }
                serde_json::to_writer(&mut *writer, key)?;
                writer.write_all(b":")?;
                write_body(value, state, writer)?;
            }
            writer.write_all(b"}")?;
        }
        Value::Array(array) => {
            writer.write_all(b"[")?;
            for (index, value) in array.iter().enumerate() {
                if index > 0 {
                    writer.write_all(b",")?;
                }
                write_body(value, state, writer)?;
            }
            writer.write_all(b"]")?;
        }
        _ => serde_json::to_writer(writer, value)?,
    }
    Ok(())
}
