use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD as URL},
    Engine as _,
};
use clinic_db::{
    api::{Command, Reply, Request},
    Clinic, Error,
};
use ed25519_dalek::{Signer, SigningKey};
use serde_json::json;

#[test]
fn setup_unlock_idle_expiry_and_safety() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let key = SigningKey::from_bytes(&[11; 32]);
    let machine = clinic_license::fingerprint("fixture");
    let claims = json!({"v":1,"key_id":"test","license_id":"fixture","customer":"test",
    "clinic_name":"مطب","plan":"monthly","features":["core"],"issued_at":"1970-01-01T00:00:00Z",
    "valid_from":"1970-01-01T00:00:00Z","expires_at":"1970-02-01T00:00:00Z",
    "machine_id_hash":machine,"max_activations":1,"seed":STANDARD.encode([44;32])});
    let data = URL.encode(claims.to_string());
    let license = format!(
        "{data}.{}",
        URL.encode(key.sign(data.as_bytes()).to_bytes())
    );
    let mut clinic = Clinic::new(
        dir.path().into(),
        machine,
        vec![("test".into(), key.verifying_key().to_bytes())],
    );
    let setup = || Command::Setup {
        license: license.clone(),
        owner: "owner".into(),
        password: "synthetic".into(),
    };
    let read = || Command::Run {
        request: Request::Settings,
    };
    let unlock = || Command::Unlock {
        password: "synthetic".into(),
    };
    let write = || Command::Run {
        request: Request::SaveProvider {
            id: None,
            name: "provider".into(),
            active: true,
        },
    };
    assert!(clinic.call(read(), 1).is_err());
    clinic.call(setup(), 1)?;
    assert!(clinic.call(setup(), 1).is_err());
    assert!(clinic
        .call(
            Command::Unlock {
                password: "wrong".into()
            },
            2
        )
        .is_err());
    clinic.call(unlock(), 3)?;
    clinic.call(write(), 5)?;
    assert!(matches!(
        clinic.call(read(), 906),
        Err(Error::Rule("locked"))
    ));
    clinic.call(unlock(), 1000)?;
    assert!(matches!(
        clinic.call(write(), 500),
        Err(Error::Rule("read_only"))
    ));
    clinic.call(Command::Lock, 1000)?;
    clinic.call(unlock(), 4_000_000)?;
    assert!(matches!(
        clinic.call(write(), 4_000_000),
        Err(Error::Rule("read_only"))
    ));
    clinic.call(read(), 4_000_000)?;
    let Reply::File { name } = clinic.call(Command::Backup, 4_000_000)? else {
        return Err("backup failed".into());
    };
    clinic.call(Command::Export, 4_000_000)?;
    assert!(clinic
        .call(
            Command::Restore {
                name: "../invalid".into()
            },
            4_000_000
        )
        .is_err());
    clinic.call(Command::Restore { name }, 4_000_000)?;
    assert!(clinic.call(read(), 4_000_000).is_err());
    clinic.call(unlock(), 4_000_000)?;
    std::fs::write(dir.path().join("store/license.lic"), "bad")?;
    assert!(clinic.call(read(), 4_000_000).is_err());
    Ok(())
}
