// Generated component ABI bindings contain unsafe pointer operations. Handwritten
// guest code remains subject to the crate's unsafe-code deny lint.
#[allow(unsafe_code)]
mod bindings {
    wit_bindgen::generate!({
        path: "wit",
        world: "task-summary",
    });
}

use bindings::exports::json_browser::ex1::calculation::{CalculationError, Guest};

struct TaskSummary;

impl Guest for TaskSummary {
    fn summarize(total: u32, completed: u32) -> Result<String, CalculationError> {
        run_fixture();
        summary(total, completed)
    }
}

fn summary(total: u32, completed: u32) -> Result<String, CalculationError> {
    if completed > total {
        return Err(CalculationError::InvalidCounts);
    }

    let result = if total == 0 {
        "No tasks yet.".to_owned()
    } else {
        // u64 avoids overflow even for u32::MAX completed tasks.
        let percent = u64::from(completed) * 100 / u64::from(total);
        let remaining = total - completed;
        let noun = if remaining == 1 { "task" } else { "tasks" };
        format!("{percent}% complete; {remaining} {noun} remaining.")
    };

    #[cfg(feature = "variant-b")]
    let result = format!("Summary B: {result}");

    if cfg!(feature = "fixture-oversized") {
        Ok("x".repeat(2048))
    } else {
        Ok(result)
    }
}

fn run_fixture() {
    #[cfg(feature = "fixture-trap")]
    panic!("EX1 deliberate guest trap");

    #[cfg(feature = "fixture-loop")]
    loop {
        core::hint::black_box(1_u32);
    }

    #[cfg(all(feature = "fixture-memory", target_arch = "wasm32"))]
    {
        // Request another 32 MiB. With the host's 16 MiB ceiling, memory.grow
        // must return failure or the host must trap; success is a failed probe.
        let previous_pages = core::arch::wasm32::memory_grow::<0>(512);
        assert_eq!(
            previous_pages,
            usize::MAX,
            "guest memory limit was not enforced"
        );
    }

    #[cfg(feature = "fixture-recursion")]
    {
        // The runtime argument and post-call black_box prevent tail-call and
        // closed-form optimization, exercising the host's Wasm stack bound.
        core::hint::black_box(recurse(core::hint::black_box(u32::MAX)));
    }
}

#[cfg(feature = "fixture-recursion")]
#[inline(never)]
fn recurse(depth: u32) -> u32 {
    if depth == 0 {
        0
    } else {
        core::hint::black_box(recurse(depth - 1)).wrapping_add(1)
    }
}

#[allow(unsafe_code)]
mod exports {
    use super::TaskSummary;
    super::bindings::export!(TaskSummary with_types_in super::bindings);
}

#[cfg(test)]
mod tests {
    use super::{CalculationError, summary};

    #[test]
    fn rejects_invalid_counts() {
        assert!(matches!(
            summary(1, 2),
            Err(CalculationError::InvalidCounts)
        ));
    }

    #[test]
    #[cfg(not(any(feature = "variant-b", feature = "fixture-oversized")))]
    fn summaries_cover_empty_fractional_and_largest_counts() {
        assert_eq!(summary(0, 0).unwrap(), "No tasks yet.");
        assert_eq!(summary(2, 1).unwrap(), "50% complete; 1 task remaining.");
        assert_eq!(summary(3, 1).unwrap(), "33% complete; 2 tasks remaining.");
        assert_eq!(
            summary(u32::MAX, u32::MAX - 1).unwrap(),
            "99% complete; 1 task remaining."
        );
        assert_eq!(
            summary(u32::MAX, u32::MAX).unwrap(),
            "100% complete; 0 tasks remaining."
        );
    }
}
