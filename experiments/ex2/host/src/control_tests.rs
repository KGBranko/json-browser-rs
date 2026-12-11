use super::*;

fn fixture(phase: &str) -> Result<Vec<u8>> {
    let start = if phase == "initialization" {
        "(loop br 0)"
    } else {
        ""
    };
    let call = if phase == "call" {
        "(loop br 0) i32.const 1"
    } else {
        "i32.const 1"
    };
    let post = if phase == "cleanup" {
        "(loop br 0)"
    } else {
        ""
    };
    Ok(wat::parse_str(format!(
        r#"(component
      (core module $m (memory (export "memory") 1)
        (func $start {start}) (start $start)
        (func (export "describe") (result i32) i32.const 0)
        (func (export "request") (param i32) (result i32) {call})
        (func (export "post") (param i32) {post}))
      (core instance $i (instantiate $m))
      (alias core export $i "memory" (core memory $memory))
      (alias core export $i "describe" (core func $describe))
      (alias core export $i "request" (core func $request))
      (alias core export $i "post" (core func $post))
      (func $d (result string) (canon lift (core func $describe) (memory $memory)))
      (func $r (param "completed" bool) (result bool) (canon lift (core func $request) (post-return $post)))
      (instance $composition (export "describe" (func $d)) (export "request-completion" (func $r)))
      (export "json-browser:ex2/composition@0.2.0" (instance $composition)))"#
    ))?)
}

#[test]
fn epochs_cancel_and_expire_initialization_call_and_cleanup_without_raising_public_fuel()
-> Result<()> {
    let runtime = runtime()?;
    for phase in ["initialization", "call", "cleanup"] {
        for cancelled in [true, false] {
            let prepared = Prepared::new(&runtime, &fixture(phase)?)?;
            let control = ExecutionControl::new(if cancelled {
                Duration::from_secs(5)
            } else {
                Duration::from_millis(2)
            });
            let done = AtomicBool::new(false);
            let error = std::thread::scope(|scope| {
                scope.spawn(|| {
                    std::thread::sleep(Duration::from_millis(2));
                    if cancelled {
                        control.cancel();
                    }
                    while !done.load(Ordering::Acquire) {
                        prepared.increment_epoch();
                        std::thread::sleep(Duration::from_millis(1));
                    }
                });
                // Private test budget exposes epochs before the ordinary finite
                // fuel wins. Every public describe/request path retains FUEL.
                let result = (|| -> Result<()> {
                    let (mut store, guest) =
                        prepared.fresh_instance(Some(&control), 1_000_000_000)?;
                    guest
                        .json_browser_ex2_composition()
                        .call_request_completion(&mut store, false)
                        .map_err(anyhow::Error::from)?;
                    Ok(())
                })();
                done.store(true, Ordering::Release);
                result.expect_err("epoch must interrupt guest work")
            });
            assert!(
                format!("{error:#}").contains(if cancelled { "cancelled" } else { "deadline" }),
                "{phase}: {error:#}"
            );
        }
    }
    let prepared = Prepared::new(&runtime, &fixture("good")?)?;
    let cancelled = ExecutionControl::new(Duration::from_secs(1));
    cancelled.cancel();
    assert!(
        prepared
            .request_completion_interruptible(false, cancelled)
            .is_err()
    );
    assert!(
        prepared.request_completion_interruptible(
            false,
            ExecutionControl::new(Duration::from_secs(1))
        )?
    );
    Ok(())
}
