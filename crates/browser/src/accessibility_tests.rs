use crate::{
    App,
    accessibility::*,
    reload_tests::{self, DocumentFile},
};
use accesskit::{
    Action, ActionData, ActionRequest, NodeId, Role, TextPosition, TextSelection, TreeId,
    TreeUpdate,
};
use serde_json::json;
use winit::{
    event::ElementState,
    keyboard::{Key, ModifiersState},
};

fn app() -> App {
    let doc = serde_json::from_str(include_str!("../../../examples/accessibility.json")).unwrap();
    let file = DocumentFile::new(&doc);
    let mut app = reload_tests::app(Some(file.0.clone()));
    app.sync_views(720.0, 420.0).unwrap();
    app
}
fn update(app: &mut App) -> TreeUpdate {
    app.sync_views(720.0, 420.0).unwrap();
    app.accessibility.tree.update(Sources {
        bar: (&app.bar.engine, &app.bar.view),
        document: (&app.engine, &app.view),
        generation: app.document_generation,
        bar_focus: app.bar_focus,
        scale: 1.0,
    })
}
fn id(app: &App, author: &str) -> NodeId {
    let runtime = app.engine.find(author).unwrap();
    app.accessibility.tree.ids[&Target {
        bar: false,
        generation: app.document_generation,
        runtime,
        part: Part::Control,
    }]
}
fn action(app: &mut App, target: NodeId, action: Action, data: Option<ActionData>) -> bool {
    app.accessibility_action(ActionRequest {
        action,
        target_tree: TreeId::ROOT,
        target_node: target,
        data,
    })
    .unwrap()
}
struct Changes(Vec<accesskit_consumer::FullNodeId>);

#[test]
fn paragraph_exposes_prose_and_one_link_per_destination_in_reading_order() {
    let file = DocumentFile::new(&json!({"version":1,"title":"Reader","root":{
        "type":"paragraph","id":"p","runs":["Read ",{"text":"part one","href":"one.json"}," or ",
            {"text":"part two","href":"two.json"},"."]
    }}));
    let mut app = reload_tests::app(Some(file.0.clone()));
    update(&mut app);
    let nodes = &app.accessibility.tree.nodes;
    let paragraph = &nodes[&id(&app, "p")];
    assert_eq!(paragraph.role(), Role::Paragraph);
    let parts: Vec<_> = paragraph
        .children()
        .iter()
        .map(|id| {
            let part = &nodes[id];
            (part.role(), part.value().or(part.label()).unwrap())
        })
        .collect();
    assert_eq!(
        parts,
        [
            (Role::Label, "Read "),
            (Role::Link, "part one"),
            (Role::Label, " or "),
            (Role::Link, "part two"),
            (Role::Label, ".")
        ]
    );
}

#[test]
fn a_group_link_is_one_named_action_and_guards_later_appends() {
    let file = DocumentFile::new(&json!({"version":1,"title":"Home","state":{"active":true},
    "root":{"type":"link","id":"home","target":"heading","label":"Visit home",
        "bindings":{"enabled":{"state":"active"}},"children":[
            {"type":"container","id":"inner","children":[{"type":"text","id":"heading","headingLevel":2,"text":"Home"}]}
        ]}}));
    let mut app = reload_tests::app(Some(file.0.clone()));
    update(&mut app);
    let home = id(&app, "home");
    let node = &app.accessibility.tree.nodes[&home];
    assert_eq!(node.role(), Role::Link);
    assert_eq!(node.label(), Some("Visit home"));
    assert!(node.supports_action(Action::Click));
    assert!(action(&mut app, home, Action::Click, None));
    assert_eq!(app.view.input.focused, app.engine.find("heading"));
    let inner = app.engine.find("inner").unwrap();
    let invalid = serde_json::from_value(
        json!({"type":"link","id":"nested","href":"other.json","text":"Other"}),
    )
    .unwrap();
    assert!(app.engine.append_child(inner, invalid).is_err());
    assert!(app.engine.find("nested").is_none());
    let valid = serde_json::from_value(json!({"type":"text","text":"Subtitle"})).unwrap();
    assert!(app.engine.append_child(inner, valid).is_ok());
    app.engine.write_state("active", json!(false)).unwrap();
    update(&mut app);
    let node = &app.accessibility.tree.nodes[&home];
    assert!(node.is_disabled());
    assert!(!node.supports_action(Action::Click));
}

#[test]
fn disclosure_restores_summary_focus_and_preserves_the_editable_child() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/section-notebook.json");
    let mut app = reload_tests::app(Some(path));
    update(&mut app);
    let section = id(&app, "field-notes");
    let summary = app.accessibility.tree.nodes[&section].children()[0];
    let initial = &app.accessibility.tree.nodes[&summary];
    assert_eq!(initial.label(), Some("Field notes"));
    assert_eq!(initial.is_expanded(), Some(false));
    assert!(initial.supports_action(Action::Expand));
    let field = app.engine.find("notes").unwrap();
    assert!(!app.engine.is_interactive(field));
    assert!(action(&mut app, summary, Action::Expand, None));
    update(&mut app);
    assert_eq!(
        app.accessibility.tree.nodes[&summary].is_expanded(),
        Some(true)
    );
    let editor = id(&app, "notes");
    assert!(action(&mut app, editor, Action::Focus, None));
    assert!(app.keyboard_input(
        &Key::Character("n".into()),
        Some("Unfinished note"),
        ElementState::Pressed,
        false
    ));
    update(&mut app);
    assert!(action(&mut app, summary, Action::Collapse, None));
    assert_eq!(update(&mut app).focus, summary);
    assert!(!app.engine.is_interactive(field));
    assert!(!app.accessibility.tree.nodes.contains_key(&editor));
    assert!(action(&mut app, summary, Action::Expand, None));
    update(&mut app);
    assert_eq!(app.engine.find("notes"), Some(field));
    assert_eq!(
        app.accessibility.tree.nodes[&id(&app, "notes")].value(),
        Some("Unfinished note")
    );
}
impl accesskit_consumer::TreeChangeHandler for Changes {
    fn node_added(&mut self, _: &accesskit_consumer::NodeRef) {}
    fn node_updated(&mut self, _: &accesskit_consumer::NodeRef, _: &accesskit_consumer::NodeRef) {}
    fn focus_moved(
        &mut self,
        _: Option<&accesskit_consumer::NodeRef>,
        _: Option<&accesskit_consumer::NodeRef>,
    ) {
    }
    fn node_removed(&mut self, node: &accesskit_consumer::NodeRef) {
        self.0.push(node.id());
    }
}

#[test]
fn document_scrollbar_exposes_range_actions_and_disappears_when_content_fits() {
    let mut app = app();
    update(&mut app);
    let scrollbar = *app
        .accessibility
        .tree
        .nodes
        .iter()
        .find(|(_, n)| n.role() == Role::ScrollBar)
        .unwrap()
        .0;
    let node = &app.accessibility.tree.nodes[&scrollbar];
    assert_eq!(node.orientation(), Some(accesskit::Orientation::Vertical));
    assert_eq!(node.min_numeric_value(), Some(0.0));
    assert_eq!(node.max_numeric_value(), Some(app.view.max_scroll_y()));
    let metrics = format!("{:?}", app.engine.metrics());
    let button = app.engine.find("add").unwrap();
    app.pointer.pressed = Some(button);
    assert!(action(&mut app, scrollbar, Action::Increment, None));
    assert_eq!(app.view.scroll_y(), 40.0);
    assert!(app.pointer.pressed.is_none());
    assert!(action(
        &mut app,
        scrollbar,
        Action::SetValue,
        Some(ActionData::NumericValue(1e6))
    ));
    assert_eq!(app.view.scroll_y(), app.view.max_scroll_y());
    assert!(!action(
        &mut app,
        scrollbar,
        Action::SetValue,
        Some(ActionData::NumericValue(f64::NAN))
    ));
    update(&mut app);
    assert_eq!(
        app.accessibility.tree.nodes[&scrollbar].numeric_value(),
        Some(app.view.scroll_y())
    );
    assert_eq!(format!("{:?}", app.engine.metrics()), metrics);
    app.sync_views(720.0, 3000.0).unwrap();
    app.accessibility.tree.update(Sources {
        bar: (&app.bar.engine, &app.bar.view),
        document: (&app.engine, &app.view),
        generation: app.document_generation,
        bar_focus: false,
        scale: 1.0,
    });
    assert!(!app.accessibility.tree.nodes.contains_key(&scrollbar));
    assert!(!action(&mut app, scrollbar, Action::Increment, None));
}

#[test]
fn semantics_deltas_focus_and_identity_survive_updates_without_runtime_work() {
    let mut app = app();
    let initial = update(&mut app);
    let mut consumer = accesskit_consumer::Tree::new(initial, true);
    let mut changes = Changes(vec![]);
    let name = id(&app, "name");
    let done = id(&app, "done");
    let priority = id(&app, "priority");
    assert_eq!(app.accessibility.tree.nodes[&name].role(), Role::TextInput);
    assert_eq!(app.accessibility.tree.nodes[&name].label(), Some("Name"));
    assert_eq!(app.accessibility.tree.nodes[&name].value(), Some("Ada"));
    assert_eq!(
        app.accessibility.tree.nodes[&id(&app, "notes")].role(),
        Role::MultilineTextInput
    );
    assert_eq!(
        app.accessibility.tree.nodes[&done].toggled(),
        Some(false.into())
    );
    assert_eq!(
        app.accessibility.tree.nodes[&priority].value(),
        Some("Normal")
    );
    let runtime_ids = app.view.order.clone();
    let created = app.engine.metrics().nodes_created;
    let evaluated = app.engine.metrics().binding_evaluation_count;
    assert!(update(&mut app).nodes.is_empty());
    assert_eq!(app.engine.metrics().binding_evaluation_count, evaluated);
    assert_eq!(app.engine.metrics().nodes_created, created);
    assert!(action(&mut app, name, Action::Focus, None));
    let focused = update(&mut app);
    assert_eq!(focused.focus, name);
    consumer.update_and_process_changes(focused, &mut changes);
    assert!(action(&mut app, done, Action::Click, None));
    let delta = update(&mut app);
    assert!(delta.tree.is_none());
    assert_eq!(
        app.accessibility.tree.nodes[&done].toggled(),
        Some(true.into())
    );
    consumer.update_and_process_changes(delta, &mut changes);
    assert_eq!(id(&app, "name"), name);
    assert_eq!(app.view.order, runtime_ids);
    app.engine.write_state("enabled", json!(false)).unwrap();
    update(&mut app);
    assert!(app.accessibility.tree.nodes[&name].is_disabled());
    assert!(!action(&mut app, name, Action::Focus, None));
}

#[test]
fn accessible_unicode_selection_edits_and_undo_use_existing_checked_path() {
    let mut app = app();
    update(&mut app);
    let notes = id(&app, "notes");
    assert!(action(
        &mut app,
        notes,
        Action::SetValue,
        Some(ActionData::Value("Aé🦀\nZ".into()))
    ));
    update(&mut app);
    let line = app.accessibility.tree.nodes[&notes].children()[0];
    assert_eq!(
        app.accessibility.tree.nodes[&line].character_lengths(),
        &[1, 2, 4, 1]
    );
    let selection = TextSelection {
        anchor: TextPosition {
            node: line,
            character_index: 1,
        },
        focus: TextPosition {
            node: line,
            character_index: 3,
        },
    };
    assert!(action(
        &mut app,
        notes,
        Action::SetTextSelection,
        Some(ActionData::SetTextSelection(selection))
    ));
    assert_eq!(app.view.input.selection.text_range(), 1..7);
    assert!(action(
        &mut app,
        notes,
        Action::ReplaceSelectedText,
        Some(ActionData::Value("X".into()))
    ));
    update(&mut app);
    assert_eq!(app.engine.state("notes"), Some(&json!("AX\nZ")));
    app.view.input.modifiers = ModifiersState::CONTROL;
    assert!(app.keyboard_input(
        &Key::Character("z".into()),
        None,
        ElementState::Pressed,
        false
    ));
    update(&mut app);
    assert_eq!(app.engine.state("notes"), Some(&json!("Aé🦀\nZ")));
    let invalid = TextSelection {
        anchor: TextPosition {
            node: line,
            character_index: 999,
        },
        focus: TextPosition {
            node: line,
            character_index: 0,
        },
    };
    assert!(!action(
        &mut app,
        notes,
        Action::SetTextSelection,
        Some(ActionData::SetTextSelection(invalid))
    ));
    assert!(action(
        &mut app,
        notes,
        Action::SetValue,
        Some(ActionData::Value("".into()))
    ));
    let mut consumer = accesskit_consumer::Tree::new(
        {
            app.accessibility.tree.reset();
            update(&mut app)
        },
        true,
    );
    consumer.update_and_process_changes(update(&mut app), &mut Changes(vec![]));
}

#[test]
fn popup_actions_cancel_or_commit_and_stale_targets_cannot_mutate() {
    let mut app = app();
    let mut consumer = accesskit_consumer::Tree::new(update(&mut app), true);
    let priority = id(&app, "priority");
    assert!(action(&mut app, priority, Action::Expand, None));
    let expanded = update(&mut app);
    let options = app.accessibility.tree.nodes[&priority].children().to_vec();
    consumer.update_and_process_changes(expanded, &mut Changes(vec![]));
    assert!(action(&mut app, options[2], Action::Focus, None));
    assert_eq!(update(&mut app).focus, options[2]);
    assert_eq!(app.engine.state("priority"), Some(&json!("normal")));
    assert!(action(&mut app, priority, Action::Collapse, None));
    update(&mut app);
    assert_eq!(app.engine.state("priority"), Some(&json!("normal")));
    assert!(!action(&mut app, options[2], Action::Click, None));
    assert!(action(&mut app, priority, Action::Expand, None));
    update(&mut app);
    let high = app.accessibility.tree.nodes[&priority].children()[2];
    assert_ne!(high, options[2]);
    assert!(action(&mut app, high, Action::Click, None));
    update(&mut app);
    assert_eq!(app.engine.state("priority"), Some(&json!("high")));
    let name = id(&app, "name");
    app.engine.write_state("shown", json!(false)).unwrap();
    assert!(!action(
        &mut app,
        name,
        Action::SetValue,
        Some(ActionData::Value("rejected".into()))
    ));
    let mut changes = Changes(vec![]);
    consumer.update_and_process_changes(update(&mut app), &mut changes);
    assert!(!changes.0.is_empty());
    assert!(app.accessibility.tree.target(name).is_none());
    app.engine.write_state("shown", json!(true)).unwrap();
    update(&mut app);
    assert_ne!(id(&app, "name"), name);
    let current = id(&app, "name");
    app.document_generation += 1;
    assert!(!action(&mut app, current, Action::Focus, None));
    update(&mut app);
    assert_ne!(id(&app, "name"), current);
}

#[test]
fn bounds_follow_physical_scale_scroll_and_hidden_and_removed_nodes_are_pruned() {
    let mut app = app();
    update(&mut app);
    let name = id(&app, "name");
    let before = app.accessibility.tree.nodes[&name].bounds().unwrap();
    app.view.scroll_by(40.0);
    let scaled = app.accessibility.tree.update(Sources {
        bar: (&app.bar.engine, &app.bar.view),
        document: (&app.engine, &app.view),
        generation: 1,
        bar_focus: false,
        scale: 2.0,
    });
    assert!(!scaled.nodes.is_empty());
    let after = app.accessibility.tree.nodes[&name].bounds().unwrap();
    assert_eq!(after.x0, 2.0 * before.x0);
    assert_eq!(after.y0, 2.0 * (before.y0 - app.view.scroll_y()));
    let runtime = app.engine.find("name").unwrap();
    app.engine.remove_subtree(runtime).unwrap();
    update(&mut app);
    assert!(app.accessibility.tree.target(name).is_none());
    assert!(!app.accessibility.tree.nodes.contains_key(&name));
    let mut options = vec![json!({"value":"normal","label":"Normal"})];
    options.extend((1..12).map(|i| json!({"value":i.to_string(),"label":format!("Choice {i}")})));
    let select=serde_json::from_value(json!({"id":"many","type":"select","label":"Many choices","value":{"state":"priority"},"options":options})).unwrap();
    app.engine.append_child(app.engine.root(), select).unwrap();
    update(&mut app);
    let many = id(&app, "many");
    action(&mut app, many, Action::Expand, None);
    update(&mut app);
    let choices = app.accessibility.tree.nodes[&many].children().to_vec();
    assert!(app.accessibility.tree.nodes[&choices[0]].bounds().is_some());
    assert!(
        app.accessibility.tree.nodes[&choices[11]]
            .bounds()
            .is_none()
    );
    assert!(action(&mut app, choices[11], Action::Focus, None));
    update(&mut app);
    assert!(
        app.accessibility.tree.nodes[&choices[11]]
            .bounds()
            .is_some()
    );
    assert!(app.accessibility.tree.nodes[&choices[0]].bounds().is_none());
}

#[test]
fn reference_app_labels_images_and_navigation_actions_preserve_host_boundaries() {
    let file = DocumentFile::new(
        &serde_json::from_str(include_str!("../../../examples/task-manager.json")).unwrap(),
    );
    let mut app = reload_tests::app(Some(file.0.clone()));
    update(&mut app);
    let board = id(&app, "task-board");
    assert_eq!(app.accessibility.tree.nodes[&board].role(), Role::Image);
    assert_eq!(
        app.accessibility.tree.nodes[&board].label(),
        Some("Task planning board")
    );
    assert!(
        !app.accessibility
            .tree
            .ids
            .keys()
            .any(|t| t.runtime == app.engine.find("task-icon").unwrap() && !t.bar)
    );
    let draft = id(&app, "draft");
    assert_eq!(app.accessibility.tree.nodes[&draft].value(), Some(""));
    let line = app.accessibility.tree.nodes[&draft].children()[0];
    assert_eq!(app.accessibility.tree.nodes[&line].value(), Some(""));
    assert!(
        app.accessibility.tree.nodes[&line]
            .character_lengths()
            .is_empty()
    );
    // Equal SetValue must still route keyboard focus to the addressed editor.
    assert!(action(
        &mut app,
        draft,
        Action::SetValue,
        Some(ActionData::Value("".into()))
    ));
    assert!(!app.bar_focus);
    assert_eq!(update(&mut app).focus, draft);
    let bar_runtime = app.bar.engine.find("address").unwrap();
    let address = app.accessibility.tree.ids[&Target {
        bar: true,
        generation: 0,
        runtime: bar_runtime,
        part: Part::Control,
    }];
    assert!(action(
        &mut app,
        address,
        Action::SetValue,
        Some(ActionData::Value("temporary address".into()))
    ));
    assert!(app.bar_focus);
    assert_eq!(app.engine.state("draft"), Some(&json!("")));
    // A navigation action has no computed-property delta; it still must dispatch.
    let target = DocumentFile::new(
        &json!({"version":1,"title":"Destination","root":{"type":"text","text":"Arrived"}}),
    );
    let button:json_browser_protocol::Node=serde_json::from_value(json!({"id":"go","type":"button","text":"Go","onClick":{"action":"navigate","path":target.0.to_str().unwrap()}})).unwrap();
    app.engine.append_child(app.engine.root(), button).unwrap();
    update(&mut app);
    let go = id(&app, "go");
    assert!(action(&mut app, go, Action::Click, None));
    assert_eq!(app.engine.title, "Destination");
    assert!(!action(&mut app, go, Action::Click, None));
    update(&mut app);
    assert!(app.accessibility.tree.target(go).is_none());
}

#[test]
fn section_link_focuses_heading_and_continues_tab_order_in_the_live_document() {
    let doc = json!({"version":1,"title":"Field guide","state":{"count":0,"shown":true},"root":{
    "type":"container","children":[
      {"type":"link","id":"skip","text":"Skip to details","target":"details"},
      {"type":"button","id":"before","text":"Earlier","onClick":{"action":"add","path":"count","value":1}},
      {"type":"image","source":"spacer.png","width":40,"height":480},
      {"type":"text","id":"details","headingLevel":2,"text":"Field notes","bindings":{"visible":{"state":"shown"}}},
      {"type":"button","id":"after","text":"Next control","onClick":{"action":"add","path":"count","value":1}},
      {"type":"image","source":"spacer.png","width":40,"height":600}
    ]}});
    let file = DocumentFile::new(&doc);
    let mut app = reload_tests::app(Some(file.0.clone()));
    app.engine.write_state("count", json!(5)).unwrap();
    update(&mut app);
    let skip = id(&app, "skip");
    let heading = id(&app, "details");
    let runtime = app.engine.find("details").unwrap();
    let node = &app.accessibility.tree.nodes[&heading];
    assert_eq!(node.role(), Role::Heading);
    assert_eq!(node.level(), Some(1)); // AccessKit uses zero-based levels.
    assert_eq!(node.label(), Some("Field notes"));
    let generation = app.document_generation;
    for reverse in [false, true] {
        assert!(action(&mut app, skip, Action::Click, None));
        assert_eq!(update(&mut app).focus, heading);
        assert_eq!(app.view.scroll_y(), app.view.rects[&runtime].y0);
        assert!(app.focus_step(reverse));
        assert_eq!(
            app.view.input.focused,
            app.engine.find(if reverse { "before" } else { "after" })
        );
    }
    app.engine.write_state("shown", json!(false)).unwrap();
    update(&mut app);
    assert!(action(&mut app, skip, Action::Click, None));
    assert_eq!(app.view.input.focused, app.engine.find("skip"));
    assert_eq!(app.document_generation, generation);
    assert_eq!(app.engine.state("count"), Some(&json!(5)));
}
