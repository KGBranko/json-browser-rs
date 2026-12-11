use super::*;
#[test]
fn guest_errors_obey_the_utf8_byte_limit() {
    let within = "é".repeat(512);
    assert_eq!(bounded_error(within.clone()), within);
    assert!(bounded_error("é".repeat(513)).len() <= 1024);
    assert!(bounded_error("x".repeat(1025)).len() <= 1024);
}
#[test]
fn rejects_wrong_interface_before_guest_start_and_rejects_imports_or_native_bytes() {
    let bytes=wat::parse_str(r#"(component (core module $m (func $start unreachable) (start $start)) (core instance (instantiate $m)))"#).unwrap();
    let error = Prepared::new(&bytes, String::new())
        .err()
        .unwrap()
        .to_string();
    assert!(
        error.contains("missing json-browser:component-pilot"),
        "{error}"
    );
    let imported = wat::parse_str(r#"(component (import "forbidden" (func)))"#).unwrap();
    assert!(
        Prepared::new(&imported, String::new())
            .err()
            .unwrap()
            .to_string()
            .contains("imports forbidden")
    );
    assert!(Prepared::new(b"native/precompiled", String::new()).is_err());
    assert!(Prepared::new(&vec![0; 8 * 1024 * 1024 + 1], String::new()).is_err());
}
