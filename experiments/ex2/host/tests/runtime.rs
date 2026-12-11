use anyhow::Result;
use json_browser_ex2_host::{MAX_COMPONENT_BYTES, MAX_DESCRIPTION_BYTES, Prepared, runtime};

const GOOD: &str = r#"{"type":"text","text":"ok"}"#;

// Tiny ordinary component fixtures let initialization and canonical cleanup be
// tested independently of Rust-generated guest implementation details.
fn fixture(start: &str, call: &str, post: &str, payload: &str) -> Result<Vec<u8>> {
    fixture_event(start, call, post, payload, "local.get 0 i32.eqz", "")
}

fn fixture_event(
    start: &str,
    call: &str,
    post: &str,
    payload: &str,
    event: &str,
    event_post: &str,
) -> Result<Vec<u8>> {
    let encode = |bytes: &[u8]| {
        bytes
            .iter()
            .map(|b| format!("\\{b:02x}"))
            .collect::<String>()
    };
    let header = encode(&[16_u32.to_le_bytes(), (payload.len() as u32).to_le_bytes()].concat());
    let escaped = encode(payload.as_bytes());
    Ok(wat::parse_str(format!(
        r#"(component
      (core module $m
        (memory (export "memory") 1)
        (data (i32.const 0) "{header}")
        (data (i32.const 16) "{escaped}")
        (func $start {start}) (start $start)
        (func $recurse (result i32) call $recurse i32.const 1 i32.add)
        (func (export "describe") (result i32) {call})
        (func (export "request-completion") (param i32) (result i32) {event})
        (func (export "event-post") (param i32) {event_post})
        (func (export "post") (param i32) {post}))
      (core instance $i (instantiate $m))
      (alias core export $i "memory" (core memory $memory))
      (alias core export $i "describe" (core func $run))
      (alias core export $i "post" (core func $post))
      (alias core export $i "request-completion" (core func $event))
      (alias core export $i "event-post" (core func $event-post))
      (func $describe (result string)
        (canon lift (core func $run) (memory $memory) (post-return $post)))
      (func $request (param "completed" bool) (result bool) (canon lift (core func $event) (post-return $event-post)))
      (instance $composition (export "describe" (func $describe)) (export "request-completion" (func $request)))
      (export "json-browser:ex2/composition@0.2.0" (instance $composition)))"#,
    ))?)
}

#[test]
fn fresh_store_recovery_after_initialization_call_memory_and_cleanup_failures() -> Result<()> {
    let runtime = runtime()?;
    let good = Prepared::new(&runtime, &fixture("", "i32.const 0", "", GOOD)?)?;
    for (start, call, post, expected) in [
        ("(loop br 0)", "i32.const 0", "", "fuel"),
        ("", "(loop br 0) i32.const 0", "", "fuel"),
        ("", "unreachable", "", "unreachable"),
        ("", "call $recurse", "", "stack"),
        ("", "i32.const 512 memory.grow drop i32.const 0", "", "grow"),
        ("", "i32.const 0", "(loop br 0)", "fuel"),
        ("", "i32.const 0", "unreachable", "unreachable"),
    ] {
        let bad = Prepared::new(&runtime, &fixture(start, call, post, GOOD)?)?;
        let error = bad.describe().err().expect("guest should fail");
        assert!(format!("{error:#}").contains(expected), "{error:#}");
        good.describe()?;
    }
    good.describe()?;
    Ok(())
}

#[test]
fn lifted_description_is_validated_before_runtime_allocation_and_recovers() -> Result<()> {
    let runtime = runtime()?;
    for (text, expected) in [
        (
            " ".repeat(MAX_DESCRIPTION_BYTES + 1),
            "description exceeds byte limit",
        ),
        ("{broken".to_owned(), "description JSON"),
        (
            r#"{"type":"text","text":{"state":"private"}}"#.to_owned(),
            "private",
        ),
    ] {
        let bad = Prepared::new(&runtime, &fixture("", "i32.const 0", "", &text)?)?;
        let error = bad.describe().err().expect("description should fail");
        assert!(format!("{error:#}").contains(expected), "{error:#}");
        let good = Prepared::new(&runtime, &fixture("", "i32.const 0", "", GOOD)?)?;
        good.describe()?;
    }
    Ok(())
}

#[test]
fn incompatible_contract_is_rejected_without_executing_initialization() -> Result<()> {
    let runtime = runtime()?;
    // This signature mismatch would otherwise start an infinite initializer.
    let wrong = wat::parse_str(
        r#"(component
        (core module $m (func $start (loop br 0)) (start $start)
            (func (export "describe") (result i32) i32.const 0))
        (core instance $i (instantiate $m))
        (alias core export $i "describe" (core func $run))
        (func $describe (result u32) (canon lift (core func $run)))
        (instance $composition (export "describe" (func $describe)))
        (export "json-browser:ex2/composition@0.2.0" (instance $composition)))"#,
    )?;
    let error = Prepared::new(&runtime, &wrong)
        .err()
        .expect("wrong signature");
    assert!(error.to_string().contains("() -> string"));
    for (bytes, expected) in [
        (
            wat::parse_str("(component (import \"host\" (func)))")?,
            "host imports",
        ),
        (wat::parse_str("(component)")?, "missing composition"),
        (vec![0; MAX_COMPONENT_BYTES + 1], "byte limit"),
        (b"not wasm".to_vec(), "ordinary component"),
        (b"\0asm\x0d\0\x01\0broken".to_vec(), "compile component"),
    ] {
        let error = Prepared::new(&runtime, &bytes)
            .err()
            .expect("invalid candidate");
        assert!(format!("{error:#}").contains(expected), "{error:#}");
    }
    Ok(())
}

#[test]
fn completion_signature_is_checked_before_guest_initialization() -> Result<()> {
    let runtime = runtime()?;
    let wrong = wat::parse_str(
        r#"(component
        (core module $m (memory (export "memory") 1)
            (func $start (loop br 0)) (start $start)
            (func (export "describe") (result i32) i32.const 0)
            (func (export "request") (param i32) (result i32) local.get 0))
        (core instance $i (instantiate $m))
        (alias core export $i "describe" (core func $run))
        (alias core export $i "memory" (core memory $memory))
        (alias core export $i "request" (core func $request))
        (func $describe (result string) (canon lift (core func $run) (memory $memory)))
        (func $request-fn (param "completed" u32) (result u32) (canon lift (core func $request)))
        (instance $composition (export "describe" (func $describe)) (export "request-completion" (func $request-fn)))
        (export "json-browser:ex2/composition@0.2.0" (instance $composition)))"#,
    )?;
    let error = Prepared::new(&runtime, &wrong)
        .err()
        .expect("wrong completion signature");
    assert!(error.to_string().contains("(completed:bool) -> bool"));
    Ok(())
}

#[test]
fn real_guest_event_failures_preserve_state_and_recover_with_fresh_stores() -> Result<()> {
    use json_browser_ex2_host::{Properties, proof};
    use serde_json::json;
    let runtime = runtime()?;
    let payload = r#"{"type":"button","text":"Complete task","onClick":{"action":"ex2emit","event":"toggle-completed"}}"#;
    let good = Prepared::new(&runtime, &fixture("", "i32.const 0", "", payload)?)?;
    let mut engine = proof::application()?;
    let parent = engine.root();
    let instance = good.describe()?.mount_component(
        &mut engine,
        parent,
        "event",
        Properties {
            label: "firstLabel",
            completed: "firstDone",
        },
    )?;
    let allocations = engine.metrics().nodes_created;
    for (start, event, post, expected) in [
        ("(loop br 0)", "i32.const 0", "", "fuel"),
        ("", "(loop br 0) i32.const 0", "", "fuel"),
        ("", "unreachable", "", "unreachable"),
        ("", "call $recurse", "", "stack"),
        ("", "i32.const 512 memory.grow drop i32.const 0", "", "grow"),
        ("", "i32.const 1", "(loop br 0)", "fuel"),
        ("", "i32.const 1", "unreachable", "unreachable"),
    ] {
        engine.write_state("firstDone", json!(false))?;
        engine.click(instance.root())?;
        let request = engine.take_component_event().unwrap();
        let bad = Prepared::new(
            &runtime,
            &fixture_event(start, "i32.const 0", "", payload, event, post)?,
        )?;
        let result = bad
            .request_completion(request.completed)
            .map_err(|e| format!("{e:#}"));
        assert!(
            result.as_ref().unwrap_err().contains(expected),
            "{result:?}"
        );
        let writes = engine.metrics().state_write_count;
        assert!(
            engine
                .complete_component_event(&request.identity, result)
                .is_err()
        );
        assert_eq!(engine.metrics().state_write_count, writes);
        assert_eq!(engine.state("firstDone"), Some(&json!(false)));
        engine.click(instance.root())?;
        let next = engine.take_component_event().unwrap();
        let result = good.request_completion(next.completed)?;
        engine.complete_component_event(&next.identity, Ok(result))?;
        assert_eq!(engine.state("firstDone"), Some(&json!(true)));
        assert_eq!(engine.metrics().nodes_created, allocations);
    }
    engine.remove_component(&instance)?;
    Ok(())
}
