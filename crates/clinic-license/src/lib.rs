//! `clinic-license` — license format, verification, machine fingerprint and lock state machine.

#![forbid(unsafe_code)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

/// The name of this crate, as published in its `Cargo.toml`.
pub const CRATE_NAME: &str = "clinic-license";

/// Returns [`CRATE_NAME`]; a trivial pure function proving the test harness works.
#[must_use]
pub const fn crate_name() -> &'static str {
    CRATE_NAME
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crate_name_matches_constant() {
        assert_eq!(crate_name(), CRATE_NAME);
        assert_eq!(crate_name(), "clinic-license");
    }
}

use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD as URL},
    Engine as _,
};
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    XChaCha20Poly1305, XNonce,
};
use clinic_protocol::{License, Manifest};
use ed25519_dalek::{Signature, VerifyingKey};
use hkdf::Hkdf;
use sha2::{Digest, Sha256};
use time::{format_description::well_known::Rfc3339, OffsetDateTime};
use zeroize::Zeroizing;

/// Seconds in one elapsed day.
pub const DAY: i64 = 86_400;

/// License policy independent of OS time or storage.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    /// Missing license.
    Unlicensed,
    /// More than two weeks remain.
    Active,
    /// Warn the user.
    ExpiringSoon,
    /// Seven days after expiry.
    Grace,
    /// Read only.
    Expired,
    /// Confirmed revocation.
    Revoked,
    /// Clock rollback.
    ClockSuspect,
    /// Bad signature or machine.
    Tampered,
}

impl State {
    /// Evaluate only after signature, dates and machine have been verified.
    #[must_use]
    pub fn at(expires: i64, now: i64, last_seen: i64, revoked: bool) -> Self {
        if revoked {
            return Self::Revoked;
        }
        if last_seen.saturating_sub(now) > 300 {
            return Self::ClockSuspect;
        }
        let left = expires.saturating_sub(now);
        if left > 14 * DAY {
            Self::Active
        } else if left > 0 {
            Self::ExpiringSoon
        } else if left >= -7 * DAY {
            Self::Grace
        } else {
            Self::Expired
        }
    }
    /// Whether clinical records may be modified.
    #[must_use]
    pub const fn writable(self) -> bool {
        matches!(self, Self::Active | Self::ExpiringSoon | Self::Grace)
    }
}

/// Stable license failures without input data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// Malformed envelope or claims.
    #[error("license_format")]
    Format,
    /// Signature, key or machine mismatch.
    #[error("license_tampered")]
    Tampered,
    /// Not yet valid.
    #[error("license_future")]
    Future,
    /// Invalid key material or unavailable randomness.
    #[error("key_error")]
    Key,
}

/// Public verification keys pinned by the host.
pub type Keys<'a> = &'a [(&'a str, [u8; 32])];

/// Salted SHA-256 machine binding (lower-case hex).
#[must_use]
pub fn fingerprint(machine_id: &str) -> String {
    format!(
        "{:x}",
        Sha256::new()
            .chain_update(b"clinic:v1:")
            .chain_update(machine_id.trim())
            .finalize()
    )
}

fn segments(input: &str) -> Result<(&str, &str), Error> {
    if input.len() > 16_384 {
        return Err(Error::Format);
    }
    input.split_once('.').ok_or(Error::Format)
}

fn check(keys: Keys<'_>, id: &str, data: &[u8], signature: &str) -> Result<(), Error> {
    let (_, bytes) = keys
        .iter()
        .find(|(name, _)| *name == id)
        .ok_or(Error::Tampered)?;
    let key = VerifyingKey::from_bytes(bytes).map_err(|_| Error::Tampered)?;
    let sig = URL.decode(signature).map_err(|_| Error::Format)?;
    key.verify_strict(
        data,
        &Signature::from_slice(&sig).map_err(|_| Error::Format)?,
    )
    .map_err(|_| Error::Tampered)
}

fn date(value: &str) -> Result<i64, Error> {
    OffsetDateTime::parse(value, &Rfc3339)
        .map(OffsetDateTime::unix_timestamp)
        .map_err(|_| Error::Format)
}

/// Signed and machine-bound license. Only this type can unwrap the database key.
pub struct Verified {
    id: String,
    expires: i64,
    kek: Zeroizing<[u8; 32]>,
}

/// Verify the exact encoded segment and claims. Expiry determines access, not key recovery.
///
/// # Errors
/// Rejects unknown keys, malformed claims, wrong binding and future validity.
pub fn verify(input: &str, keys: Keys<'_>, machine: &str, now: i64) -> Result<Verified, Error> {
    let (payload, signature) = segments(input)?;
    let json = Zeroizing::new(URL.decode(payload).map_err(|_| Error::Format)?);
    let claims: License = serde_json::from_slice(&json).map_err(|_| Error::Format)?;
    check(keys, &claims.key_id, payload.as_bytes(), signature)?;
    if machine.len() != 64
        || !machine.bytes().all(|b| b.is_ascii_hexdigit())
        || machine != claims.machine_id_hash
    {
        return Err(Error::Tampered);
    }
    let start = date(&claims.valid_from)?;
    let issued = date(&claims.issued_at)?;
    let expires = date(&claims.expires_at)?;
    if claims.v != 1
        || claims.license_id.trim().is_empty()
        || claims.max_activations == 0
        || start >= expires
        || issued >= expires
        || expires - start > 366 * DAY
        || !claims.features.iter().any(|f| f == "core")
    {
        return Err(Error::Format);
    }
    if start > now || issued > now {
        return Err(Error::Future);
    }
    let seed = Zeroizing::new(STANDARD.decode(&claims.seed).map_err(|_| Error::Format)?);
    if seed.len() != 32 {
        return Err(Error::Format);
    }
    let mut kek = Zeroizing::new([0; 32]);
    Hkdf::<Sha256>::new(None, &seed)
        .expand(b"clinic-db-kek", kek.as_mut())
        .map_err(|_| Error::Key)?;
    Ok(Verified {
        id: claims.license_id.clone(),
        expires,
        kek,
    })
}

impl Verified {
    /// Non-secret activation identifier.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }
    /// Evaluate access using persisted clock and revocation evidence.
    #[must_use]
    pub fn state(&self, now: i64, last_seen: i64, revoked: bool) -> State {
        State::at(self.expires, now, last_seen, revoked)
    }
    /// Generate and wrap a new random database key. Persist only this envelope.
    ///
    /// # Errors
    /// Returns a key error on OS entropy or encryption failure.
    pub fn provision(&self) -> Result<Vec<u8>, Error> {
        let mut dek = Zeroizing::new([0u8; 32]);
        let mut nonce = [0u8; 24];
        getrandom::fill(dek.as_mut()).map_err(|_| Error::Key)?;
        getrandom::fill(&mut nonce).map_err(|_| Error::Key)?;
        let mut result = nonce.to_vec();
        result.extend(
            XChaCha20Poly1305::new((&*self.kek).into())
                .encrypt(XNonce::from_slice(&nonce), dek.as_slice())
                .map_err(|_| Error::Key)?,
        );
        Ok(result)
    }
    /// Recover an authenticated `SQLCipher` key.
    ///
    /// # Errors
    /// Rejects malformed envelopes and keys from other subscriptions.
    pub fn recover(&self, wrapped: &[u8]) -> Result<Zeroizing<[u8; 32]>, Error> {
        if wrapped.len() != 72 {
            return Err(Error::Key);
        }
        let (nonce, body) = wrapped.split_at(24);
        let plain = Zeroizing::new(
            XChaCha20Poly1305::new((&*self.kek).into())
                .decrypt(XNonce::from_slice(nonce), body)
                .map_err(|_| Error::Key)?,
        );
        plain
            .as_slice()
            .try_into()
            .map(Zeroizing::new)
            .map_err(|_| Error::Key)
    }
}

/// Verify signed manifest before trusting download metadata.
///
/// # Errors
/// Rejects malformed, unsigned, insecure or wrong-target downloads.
pub fn manifest(input: &str, keys: Keys<'_>, os: &str, arch: &str) -> Result<Manifest, Error> {
    let (payload, signature) = segments(input)?;
    let m: Manifest = serde_json::from_slice(&URL.decode(payload).map_err(|_| Error::Format)?)
        .map_err(|_| Error::Format)?;
    check(keys, &m.key_id, payload.as_bytes(), signature)?;
    if m.v != 1
        || m.os != os
        || m.arch != arch
        || !m.url.starts_with("https://")
        || m.size == 0
        || m.size > 512 * 1024 * 1024
    {
        return Err(Error::Format);
    }
    Ok(m)
}

/// Independently verify the raw binary before installation.
///
/// # Errors
/// Rejects a mismatched length, digest, key or Ed25519 signature.
pub fn check_binary(m: &Manifest, keys: Keys<'_>, bytes: &[u8]) -> Result<(), Error> {
    if m.size != bytes.len() as u64 || m.sha256 != format!("{:x}", Sha256::digest(bytes)) {
        return Err(Error::Tampered);
    }
    check(keys, &m.key_id, bytes, &m.signature)
}

/// Validate a grouped Crockford Base32 identifier with a weighted check symbol.
/// This catches transcription errors and does not authorize any operation.
#[must_use]
pub fn valid_key(input: &str) -> bool {
    const ALPHABET: &[u8] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    if input.len() != 23 || input.split('-').any(|g| g.len() != 5) {
        return false;
    }
    let mut sum = 0;
    for (i, c) in input.bytes().filter(|c| *c != b'-').enumerate() {
        let Some(v) = ALPHABET.iter().position(|b| *b == c) else {
            return false;
        };
        sum += v * (2 * i + 1);
    }
    sum % 32 == 0
}

#[cfg(test)]
mod key_tests {
    #[test]
    fn checks_groups_alphabet_and_checksum() {
        assert!(super::valid_key("00000-00000-00000-00000"));
        for k in ["", "00000-00000-00000-00001", "00000-00000-00000-0000I"] {
            assert!(!super::valid_key(k));
        }
    }
}
