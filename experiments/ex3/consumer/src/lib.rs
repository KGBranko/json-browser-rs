// Only generated canonical ABI code may use unsafe operations.
#[allow(unsafe_code)]
mod bindings {
    wit_bindgen::generate!({ path: "wit", world: "consumer" });
}

struct Consumer;

impl bindings::exports::json_browser::ex3::client::Guest for Consumer {
    fn render(total: u32, completed: u32) -> Result<String, ()> {
        if cfg!(feature = "trap") && completed == 0 {
            panic!("EX3 consumer fixture trap");
        }
        let result = bindings::json_browser::ex3::task_service::summarize(total, completed)?;
        if cfg!(feature = "double-call") && completed == 0 {
            // A second delegated call must trap even though each guest has fuel.
            bindings::json_browser::ex3::task_service::summarize(total, completed)?;
        }
        Ok(format!("Consumer: {result}"))
    }
}

#[allow(unsafe_code)]
mod exports {
    use super::Consumer;
    super::bindings::export!(Consumer with_types_in super::bindings);
}
