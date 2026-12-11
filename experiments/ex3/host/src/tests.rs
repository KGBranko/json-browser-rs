use super::*;

// Canonical result<string> layout: tag, aligned string pointer and length.
pub(super) fn fixture(
    consumer: bool,
    start: &str,
    call: &str,
    post: &str,
    payload: &str,
) -> Result<Vec<u8>> {
    let escaped = |bytes: &[u8]| {
        bytes
            .iter()
            .map(|b| format!("\\{b:02x}"))
            .collect::<String>()
    };
    let header = escaped(
        &[
            0_u32.to_le_bytes(),
            16_u32.to_le_bytes(),
            (payload.len() as u32).to_le_bytes(),
        ]
        .concat(),
    );
    let text = escaped(payload.as_bytes());
    let import = if consumer {
        format!(
            r#"(import "{SERVICE}" (instance (export "summarize" (func (param "total" u32) (param "completed" u32) (result (result string))))))"#
        )
    } else {
        String::new()
    };
    let interface = if consumer { CLIENT } else { SERVICE };
    let name = if consumer { "render" } else { "summarize" };
    Ok(wat::parse_str(format!(
        r#"(component {import}
      (core module $m
        (memory (export "memory") 1)
        (data (i32.const 0) "{header}") (data (i32.const 16) "{text}")
        (func $start {start}) (start $start)
        (func (export "run") (param i32 i32) (result i32) {call})
        (func (export "post") (param i32) {post}))
      (core instance $i (instantiate $m))
      (alias core export $i "memory" (core memory $memory))
      (alias core export $i "run" (core func $run))
      (alias core export $i "post" (core func $post))
      (func $f (param "total" u32) (param "completed" u32) (result (result string))
        (canon lift (core func $run) (memory $memory) (post-return $post)))
      (instance $api (export "{name}" (func $f)))
      (export "{interface}" (instance $api)))"#
    ))?)
}

#[test]
fn exact_versions_signatures_and_service_authority_are_checked_before_start() -> Result<()> {
    let engine = runtime()?;
    let good_consumer = fixture(true, "(loop br 0)", "i32.const 0", "", "ok")?;
    // A forbidden provider interface never becomes an implicit consumer grant.
    let extra = r#"(import "json-browser:ex3/provider-admin@0.1.0" (instance))"#;
    let service_import = format!(
        r#"(import "{SERVICE}" (instance
        (export "summarize" (func (param "total" u32) (param "completed" u32) (result (result string))))))"#
    );
    for (bytes, consumer, expected) in [
        (
            wat::parse_str(format!("(component {service_import} {extra})"))?,
            true,
            "may import only",
        ),
        (
            wat::parse_str(format!(r#"(component {extra})"#))?,
            true,
            "may import only",
        ),
        (
            wat::parse_str(r#"(component (import "host" (func)))"#)?,
            false,
            "imports are forbidden",
        ),
        (wat::parse_str(r#"(component)"#)?, false, "missing exact"),
    ] {
        let error = Prepared::new(&engine, &bytes, consumer)
            .err()
            .expect("invalid interface");
        assert!(format!("{error:#}").contains(expected), "{error:#}");
    }
    let wrong = |version: &str, result: &str| {
        wat::parse_str(format!(
            r#"(component
      (core module $m (func $start (loop br 0)) (start $start)
        (func (export "run") (param i32 i32) (result i32) i32.const 0))
      (core instance $i (instantiate $m))
      (alias core export $i "run" (core func $run))
      (func $f (param "total" u32) (param "completed" u32) (result {result}) (canon lift (core func $run)))
      (instance $api (export "summarize" (func $f)))
      (export "json-browser:ex3/task-service@{version}" (instance $api)))"#
        ))
    };
    for (bytes, expected) in [
        (wrong("0.2.0", "u32")?, "missing exact"),
        (wrong("0.1.0", "u32")?, "result<string>"),
    ] {
        let error = Prepared::new(&engine, &bytes, false)
            .err()
            .expect("preflight must reject");
        assert!(format!("{error:#}").contains(expected), "{error:#}");
    }
    // This validates without executing its intentionally infinite initializer.
    Prepared::new(&engine, &good_consumer, true)?;
    Ok(())
}

#[test]
fn missing_selection_and_failed_reload_preserve_the_selected_immutable_provider() -> Result<()> {
    let engine = runtime()?;
    let mut session = Session::new(&engine, &fixture(true, "", "i32.const 0", "", "client")?)?;
    assert!(
        session
            .call(3, 1)
            .unwrap_err()
            .to_string()
            .contains("explicitly selected")
    );
    let mut bytes = fixture(false, "", "i32.const 0", "", "provider")?;
    session.reload_provider(&bytes)?;
    let selected = session.provider.clone().unwrap();
    bytes.fill(0);
    assert_eq!(selected.call(3, 1)?, Ok("provider".into()));
    for candidate in [
        b"not wasm".to_vec(),
        vec![0; MAX_COMPONENT_BYTES + 1],
        wat::parse_str("(component)")?,
    ] {
        assert!(session.reload_provider(&candidate).is_err());
        assert!(Arc::ptr_eq(&selected, session.provider.as_ref().unwrap()));
        assert_eq!(
            session.provider.as_ref().unwrap().call(3, 1)?,
            Ok("provider".into())
        );
    }
    assert_eq!(session.call(3, 1)?, Ok("client".into()));
    Ok(())
}

#[test]
fn provider_initialization_call_cleanup_and_output_failures_release_fresh_stores() -> Result<()> {
    let engine = runtime()?;
    let good = Provider {
        prepared: Prepared::new(
            &engine,
            &fixture(false, "", "i32.const 0", "", "ok")?,
            false,
        )?,
    };
    for (start, call, post, expected) in [
        ("(loop br 0)", "i32.const 0", "", "fuel"),
        ("", "(loop br 0) i32.const 0", "", "fuel"),
        ("", "unreachable", "", "unreachable"),
        ("", "i32.const 0", "(loop br 0)", "fuel"),
    ] {
        let bad = Provider {
            prepared: Prepared::new(&engine, &fixture(false, start, call, post, "ok")?, false)?,
        };
        let error = bad.call(3, 1).unwrap_err();
        assert!(format!("{error:#}").contains(expected), "{error:#}");
        assert_eq!(good.call(3, 1)?, Ok("ok".into()));
    }
    let oversized = Provider {
        prepared: Prepared::new(
            &engine,
            &fixture(
                false,
                "",
                "i32.const 0",
                "",
                &"x".repeat(MAX_SERVICE_BYTES + 1),
            )?,
            false,
        )?,
    };
    assert!(
        oversized
            .call(3, 1)
            .unwrap_err()
            .to_string()
            .contains("result exceeds")
    );
    assert_eq!(good.call(3, 1)?, Ok("ok".into()));
    Ok(())
}

#[test]
fn consumer_initialization_call_cleanup_and_output_are_also_bounded() -> Result<()> {
    let engine = runtime()?;
    let provider = fixture(false, "", "i32.const 0", "", "ok")?;
    for (start, call, post, text, expected) in [
        ("(loop br 0)", "i32.const 0", "", "ok".to_owned(), "fuel"),
        ("", "(loop br 0) i32.const 0", "", "ok".to_owned(), "fuel"),
        ("", "i32.const 0", "(loop br 0)", "ok".to_owned(), "fuel"),
        (
            "",
            "i32.const 0",
            "",
            "x".repeat(MAX_CLIENT_BYTES + 1),
            "result exceeds",
        ),
    ] {
        let mut session = Session::new(&engine, &fixture(true, start, call, post, &text)?)?;
        session.reload_provider(&provider)?;
        let error = session.call(3, 1).unwrap_err();
        assert!(format!("{error:#}").contains(expected), "{error:#}");
    }
    Ok(())
}
