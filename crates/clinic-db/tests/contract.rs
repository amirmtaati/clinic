#[test]
fn desktop_contract_matches_rust() {
    let generated = clinic_db::api::typescript();
    assert!(generated.contains(r#""action": "run""#));
    assert!(generated.contains(r#""op": "save_patient""#));
    assert_eq!(
        generated,
        include_str!("../../../apps/clinic-app/src-tauri/clinic.generated.ts"),
        "run cargo run -p clinic-db --example bindings"
    );
}
