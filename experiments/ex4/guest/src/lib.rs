#[allow(unsafe_code)]
mod bindings {
    wit_bindgen::generate!({ path: "wit", world: "custom-control" });
}

struct CustomControl;

impl bindings::exports::json_browser::ex2::composition::Guest for CustomControl {
    fn describe() -> String {
        r#"{"type":"container","layout":{"gap":8},"children":[
          {"type":"text","text":["if",{"state":"completed"},"Completed",["concat","Open: ",{"state":"label"}]]},
          {"type":"button","id":"toggle","bindings":{"enabled":["if",["eq",{"state":"label"},""],false,true]},"text":["if",{"state":"completed"},"Reopen task","Complete task"],"onClick":{"action":"ex2emit","event":"toggle-completed"}}
        ]}"#.to_owned()
    }
    fn request_completion(completed: bool) -> bool {
        !completed
    }
}

impl bindings::exports::json_browser::ex4::drawing::Guest for CustomControl {
    fn describe() -> String {
        drawing().to_owned()
    }
}

fn drawing() -> &'static str {
    if cfg!(feature = "variant-b") {
        r#"{"target":"toggle","width":180,"height":140,"frames":[
          {"name":"Complete task","commands":[
            {"op":"rect","bounds":[-40,-40,220,180],"color":[49,35,89]},
            {"op":"polygon","points":[[90,14],[150,70],[90,126],[30,70]],"color":[219,143,255]},
            {"op":"circle","center":[90,70],"radius":22,"color":[49,35,89]}]},
          {"name":"Reopen task","commands":[
            {"op":"rect","bounds":[-40,-40,220,180],"color":[49,35,89]},
            {"op":"polygon","points":[[90,14],[150,70],[90,126],[30,70]],"color":[101,235,195]},
            {"op":"polygon","points":[[60,70],[73,57],[87,72],[111,45],[125,58],[87,99]],"color":[49,35,89]}]}
        ]}"#
    } else {
        r#"{"target":"toggle","width":180,"height":140,"frames":[
          {"name":"Complete task","commands":[
            {"op":"rect","bounds":[-40,-40,220,180],"color":[24,48,78]},
            {"op":"circle","center":[90,70],"radius":54,"color":[99,179,255]},
            {"op":"circle","center":[90,70],"radius":33,"color":[24,48,78]},
            {"op":"circle","center":[90,70],"radius":12,"color":[99,179,255]}]},
          {"name":"Reopen task","commands":[
            {"op":"rect","bounds":[-40,-40,220,180],"color":[24,48,78]},
            {"op":"circle","center":[90,70],"radius":54,"color":[77,216,151]},
            {"op":"polygon","points":[[54,70],[68,56],[84,74],[111,44],[126,58],[84,103]],"color":[24,48,78]}]}
        ]}"#
    }
}

#[allow(unsafe_code)]
mod exports {
    use super::CustomControl;
    super::bindings::export!(CustomControl with_types_in super::bindings);
}
