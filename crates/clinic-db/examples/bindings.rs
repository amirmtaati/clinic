//! Regenerate the TypeScript wire declarations.
#![forbid(unsafe_code)]
fn main() -> std::io::Result<()> {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../apps/clinic-app/src-tauri/clinic.generated.ts");
    std::fs::write(file, clinic_db::api::typescript())
}
