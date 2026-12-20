#![allow(clippy::indexing_slicing)]
use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD as URL},
    Engine as _,
};
use clinic_license::{check_binary, fingerprint, manifest, verify, Error, State};
use ed25519_dalek::{Signer, SigningKey};
use serde_json::json;
use sha2::{Digest, Sha256};

fn sign(key: &SigningKey, json: &serde_json::Value) -> String {
    let data = URL.encode(json.to_string());
    format!(
        "{data}.{}",
        URL.encode(key.sign(data.as_bytes()).to_bytes())
    )
}

#[test]
fn exact_segment_binding_and_recovery() -> Result<(), Error> {
    let key = SigningKey::from_bytes(&[13; 32]);
    let keys = &[
        ("old", [0; 32]),
        ("current", key.verifying_key().to_bytes()),
    ];
    let machine = fingerprint("sample");
    let mut claims = json!({"v":1,"key_id":"current","license_id":"fixture","customer":"test",
     "clinic_name":"مطب","plan":"monthly","features":["core"],"issued_at":"1970-01-01T00:00:00Z",
     "valid_from":"1970-01-01T00:00:00Z","expires_at":"1970-02-01T00:00:00Z",
     "machine_id_hash":machine,"max_activations":1,"seed":STANDARD.encode([15;32])});
    let file = sign(&key, &claims);
    let license = verify(&file, keys, &machine, 1)?;
    assert_eq!(license.id(), "fixture");
    assert_eq!(license.state(1, 0, false), State::Active);
    assert!(matches!(
        verify(&file, keys, &machine, -1),
        Err(Error::Future)
    ));
    assert!(matches!(
        verify(&file, keys, "other", 1),
        Err(Error::Tampered)
    ));
    assert!(verify(&file, &[], &machine, 1).is_err());
    assert!(verify(&"x".repeat(16385), keys, &machine, 1).is_err());
    let (_, sig) = file.split_once('.').ok_or(Error::Format)?;
    let changed = format!("{}.{}", URL.encode(format!(" {claims}")), sig);
    assert!(matches!(
        verify(&changed, keys, &machine, 1),
        Err(Error::Tampered)
    ));
    let mut wrapped = license.provision()?;
    let dek = license.recover(&wrapped)?;
    claims["machine_id_hash"] = json!(fingerprint("new"));
    let moved = verify(&sign(&key, &claims), keys, &fingerprint("new"), 4_000_000)?;
    assert_eq!(moved.state(4_000_000, 0, false), State::Expired);
    assert!(dek == moved.recover(&wrapped)?);
    claims["seed"] = json!(STANDARD.encode([16; 32]));
    assert!(verify(&sign(&key, &claims), keys, &fingerprint("new"), 1)?
        .recover(&wrapped)
        .is_err());
    claims["seed"] = json!("AA==");
    assert!(verify(&sign(&key, &claims), keys, &fingerprint("new"), 1).is_err());
    claims["v"] = json!(2);
    assert!(verify(&sign(&key, &claims), keys, &fingerprint("new"), 1).is_err());
    wrapped.reverse();
    assert!(license.recover(&wrapped).is_err());
    assert!(license.recover(&[]).is_err());
    Ok(())
}

#[test]
fn installer_requires_matching_target_digest_and_signature() -> Result<(), Error> {
    let key = SigningKey::from_bytes(&[4; 32]);
    let keys = &[("test", key.verifying_key().to_bytes())];
    let bytes = b"synthetic";
    let file = sign(
        &key,
        &json!({"v":1,"key_id":"test","version":"1","os":"linux","arch":"x86_64",
     "url":"https://example.invalid/test","size":bytes.len(),"sha256":format!("{:x}",Sha256::digest(bytes)),
     "signature":URL.encode(key.sign(bytes).to_bytes())}),
    );
    let mut m = manifest(&file, keys, "linux", "x86_64")?;
    check_binary(&m, keys, bytes)?;
    assert!(manifest(&file, keys, "windows", "x86_64").is_err());
    assert!(check_binary(&m, keys, b"synthetiC").is_err());
    m.signature.clear();
    assert!(check_binary(&m, keys, bytes).is_err());
    Ok(())
}
