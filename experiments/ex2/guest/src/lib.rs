// Only the generated canonical ABI bindings may use unsafe operations.
#[allow(unsafe_code)]
mod bindings {
    wit_bindgen::generate!({ path: "wit", world: "task-status" });
}

use bindings::exports::json_browser::ex2::composition::Guest;

struct TaskStatus;

impl Guest for TaskStatus {
    fn describe() -> String {
        description().to_owned()
    }
    fn request_completion(completed: bool) -> bool {
        !completed
    }
}

// The guest, rather than the host, chooses composition and wording. Both
// versions use the same two property slots and the same WIT interface.
fn description() -> &'static str {
    if cfg!(feature = "variant-b") {
        r#"{"type":"container","layout":{"direction":"row","gap":12},"children":[
          {"type":"text","id":"badge","text":["if",{"state":"completed"},"Finished","In progress"]},
          {"type":"text","id":"label","text":{"state":"label"}},
          {"type":"button","id":"toggle","bindings":{"enabled":["if",["eq",{"state":"label"},""],false,true]},"text":["if",{"state":"completed"},"Reopen task","Finish task"],"onClick":{"action":"ex2emit","event":"toggle-completed"}}
        ]}"#
    } else {
        r#"{"type":"container","layout":{"direction":"column","gap":6},"children":[
          {"type":"text","id":"status","text":["if",{"state":"completed"},"Completed",["concat","Open: ",{"state":"label"}]]},
          {"type":"button","id":"toggle","bindings":{"enabled":["if",["eq",{"state":"label"},""],false,true]},"text":["if",{"state":"completed"},"Reopen task","Complete task"],"onClick":{"action":"ex2emit","event":"toggle-completed"}}
        ]}"#
    }
}

#[allow(unsafe_code)]
mod exports {
    use super::TaskStatus;
    super::bindings::export!(TaskStatus with_types_in super::bindings);
}
