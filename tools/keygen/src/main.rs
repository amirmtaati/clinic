#![forbid(unsafe_code)]
//! Test-only ephemeral issuer. Never persists the private signing key.
use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD as URL},
    Engine as _,
};
use clinic_protocol::{License, Plan};
use ed25519_dalek::{Signer, SigningKey};
use std::{fs, io::Write, path::Path};
use time::{format_description::well_known::Rfc3339, Duration, OffsetDateTime};
use zeroize::Zeroizing;

fn save(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut options = fs::OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options
        .write(true)
        .create_new(true)
        .open(path)?
        .write_all(bytes)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let dir = args
        .next()
        .ok_or("expected new output directory and machine hash")?;
    let machine = args.next().ok_or("missing machine hash")?;
    let mut private = Zeroizing::new([0; 32]);
    let mut seed = Zeroizing::new([0; 32]);
    getrandom::fill(private.as_mut()).map_err(|_| "randomness unavailable")?;
    getrandom::fill(seed.as_mut()).map_err(|_| "randomness unavailable")?;
    let key = SigningKey::from_bytes(&private);
    let now = OffsetDateTime::now_utc().replace_nanosecond(0)?;
    let license = License {
        v: 1,
        license_id: "development".into(),
        key_id: "dev".into(),
        customer: "test".into(),
        clinic_name: "مطب آزمایشی".into(),
        plan: Plan::Monthly,
        features: vec!["core".into(), "finance".into()],
        issued_at: now.format(&Rfc3339)?,
        valid_from: now.format(&Rfc3339)?,
        expires_at: (now + Duration::days(30)).format(&Rfc3339)?,
        max_activations: 1,
        machine_id_hash: machine.clone(),
        seed: STANDARD.encode(seed.as_slice()),
    };
    let json = Zeroizing::new(serde_json::to_vec(&license)?);
    let segment = Zeroizing::new(URL.encode(json.as_slice()));
    let signature = key.sign(segment.as_bytes());
    let file = Zeroizing::new(format!(
        "{}.{}",
        segment.as_str(),
        URL.encode(signature.to_bytes())
    ));
    let public = key.verifying_key().to_bytes();
    clinic_license::verify(&file, &[("dev", public)], &machine, now.unix_timestamp())?;
    let path = Path::new(&dir);
    fs::create_dir(path)?;
    save(&path.join("dev.pub"), URL.encode(public).as_bytes())?;
    save(&path.join("license.lic"), file.as_bytes())?;
    Ok(())
}
