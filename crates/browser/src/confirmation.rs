use json_browser_engine::RemovalPreview;
use rfd::MessageButtons;
use std::fmt::Write;

const PAGE_SIZE: usize = 8;

pub(super) fn review(
    message: &str,
    preview: Option<&RemovalPreview>,
    mut show: impl FnMut(&str, MessageButtons) -> bool,
) -> bool {
    let Some(preview) = preview else {
        return show(message, MessageButtons::OkCancel);
    };
    let count = preview.items.len();
    let noun = if preview.total == 1 { "item" } else { "items" };
    let summary = format!(
        "{message}\n\n{count} of {} {noun} will be removed.",
        preview.total
    );
    if count == 0 {
        show(&summary, MessageButtons::Ok);
        return false;
    }
    let pages = count.div_ceil(PAGE_SIZE);
    for (page, items) in preview.items.chunks(PAGE_SIZE).enumerate() {
        let mut body = summary.clone();
        body.push('\n');
        for item in items {
            let mut chars = item.label.chars().map(|c| if c == '\n' { ' ' } else { c });
            let label: String = chars.by_ref().take(80).collect();
            let suffix = if chars.next().is_some() { "…" } else { "" };
            write!(body, "\n{}. {label}{suffix}", item.position).unwrap();
        }
        if pages > 1 {
            write!(body, "\n\nPage {} of {pages}. ", page + 1).unwrap();
            if page + 1 < pages {
                body.push_str("Choose OK to review the next page.");
            } else {
                write!(body, "Choose OK to remove all {count} listed items.").unwrap();
            }
        }
        if !show(&body, MessageButtons::OkCancel) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use json_browser_engine::Engine;
    use json_browser_protocol::parse;
    use serde_json::{Value, json};

    #[test]
    fn preview_shows_every_matching_row_before_acceptance() {
        let doc = include_str!("../../../examples/packing-list.json");
        let mut engine = Engine::new(parse(doc, "packing list").unwrap()).unwrap();
        let button = engine.find("remove-packed").unwrap();
        engine.click(button).unwrap();
        assert!(!review(
            "Remove?",
            engine.removal_preview(),
            |body, buttons| {
                assert!(matches!(buttons, MessageButtons::Ok));
                assert!(body.contains("0 of 2 items"));
                true
            }
        ));
        engine.finish_confirmation(false).unwrap();
        let rows: Vec<_> = (0..10).map(|id| json!({"id":id.to_string(),"name":format!("Bag {id}"),"quantity":1,"packed":id!=1})).collect();
        engine.write_state("items", Value::Array(rows)).unwrap();
        engine.click(button).unwrap();
        let mut pages = Vec::new();
        assert!(review(
            "Remove?",
            engine.removal_preview(),
            |body, buttons| {
                assert!(matches!(buttons, MessageButtons::OkCancel));
                pages.push(body.to_owned());
                true
            }
        ));
        assert_eq!(pages.len(), 2);
        assert!(pages[0].contains("9 of 10 items") && pages[0].contains("next page"));
        assert!(pages[1].contains("10. Bag 9") && pages[1].contains("remove all 9"));
        let lines: Vec<_> = pages
            .iter()
            .flat_map(|page| page.lines())
            .filter(|s| s.contains(". Bag "))
            .collect();
        assert_eq!(
            lines,
            [
                "1. Bag 0",
                "3. Bag 2",
                "4. Bag 3",
                "5. Bag 4",
                "6. Bag 5",
                "7. Bag 6",
                "8. Bag 7",
                "9. Bag 8",
                "10. Bag 9"
            ]
        );
        assert!(!review("Remove?", engine.removal_preview(), |body, _| {
            !body.contains("Page 2")
        }));
        engine.finish_confirmation(false).unwrap();
        assert_eq!(engine.state("items").unwrap().as_array().unwrap().len(), 10);
    }
}
