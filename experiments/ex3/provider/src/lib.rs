#[allow(unsafe_code)]
mod bindings {
    wit_bindgen::generate!({ path: "wit", world: "provider" });
}

struct Provider;

impl bindings::exports::json_browser::ex3::task_service::Guest for Provider {
    fn summarize(total: u32, completed: u32) -> Result<String, ()> {
        if cfg!(feature = "trap") {
            panic!("EX3 provider fixture trap");
        }
        if cfg!(feature = "spin") {
            loop {
                core::hint::black_box(1_u32);
            }
        }
        if cfg!(feature = "oversized") {
            return Ok("x".repeat(1025));
        }
        summary(total, completed)
    }
}

fn summary(total: u32, completed: u32) -> Result<String, ()> {
    let remaining = total.checked_sub(completed).ok_or(())?;
    if cfg!(feature = "variant-b") {
        Ok(format!(
            "{completed}/{total} completed; {remaining} left (provider B)"
        ))
    } else {
        Ok(format!("{remaining} remaining (provider A)"))
    }
}

impl bindings::exports::json_browser::ex3::provider_admin::Guest for Provider {
    fn marker() -> u32 {
        73
    }
}

#[allow(unsafe_code)]
mod exports {
    use super::Provider;
    super::bindings::export!(Provider with_types_in super::bindings);
}

#[cfg(test)]
mod tests {
    #[test]
    fn summary_handles_empty_invalid_and_largest_counts() {
        for (total, completed) in [(0, 0), (3, 1), (u32::MAX, u32::MAX - 1)] {
            let text = super::summary(total, completed).unwrap();
            assert!(text.contains(&(total - completed).to_string()));
        }
        assert_eq!(super::summary(1, 2), Err(()));
    }
}
