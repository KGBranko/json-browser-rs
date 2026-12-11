use anyhow::Result;
use json_browser_ex2_host::{Description, Properties, proof};
use serde_json::json;

#[test]
fn only_semantic_event_buttons_are_admitted_and_mapped_by_the_host() -> Result<()> {
    let mut engine = proof::application()?;
    let parent = engine.root();
    let props = Properties {
        label: "firstLabel",
        completed: "firstDone",
    };
    let button = json!({"type":"button","id":"toggle","text":["if",{"state":"completed"},"Reopen task","Complete task"],
        "onClick":{"action":"ex2emit","event":"toggle-completed"}});
    let description = Description::parse(&button.to_string())?;
    assert!(
        description
            .mount(&mut engine, parent, "ordinary", props)
            .is_err()
    );
    let component = description.mount_component(&mut engine, parent, "trusted", props)?;
    engine.click(component.root())?;
    let request = engine.take_component_event().unwrap();
    assert_eq!(request.identity.instance, component);
    assert!(!request.completed);
    engine.complete_component_event(&request.identity, Ok(true))?;
    assert_eq!(
        engine.node(component.root()).unwrap().text.as_deref(),
        Some("Reopen task")
    );
    engine.remove_component(&component)?;

    let allocations = engine.metrics().nodes_created;
    for action in [
        json!({"action":"toggle","path":"completed"}),
        json!({"action":"set","path":"completed","value":true}),
        json!({"action":"navigate","path":"other.json"}),
        json!({"action":"ex2emit","event":"toggle-completed","path":"firstDone"}),
        json!({"action":"ex2emit","event":"other"}),
    ] {
        let mut bad = button.clone();
        bad["onClick"] = action;
        // The hidden branch is validated too.
        let tree = json!({"type":"container","bindings":{"visible":false},"children":[bad]});
        assert!(Description::parse(&tree.to_string()).is_err());
    }
    let mut bad = button;
    bad["bindings"] = json!({"enabled":["if",false,{"state":"private"},true]});
    assert!(Description::parse(&bad.to_string()).is_err());
    assert_eq!(engine.metrics().nodes_created, allocations);
    Ok(())
}
