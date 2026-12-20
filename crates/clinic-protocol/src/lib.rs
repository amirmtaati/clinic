//! `clinic-protocol` — shared request/response types for activation and manifests.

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
pub const CRATE_NAME: &str = "clinic-protocol";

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
        assert_eq!(crate_name(), "clinic-protocol");
    }
}

use serde::{Deserialize, Serialize};
use zeroize::Zeroize;

/// Subscription period encoded in a v1 license.
#[derive(Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Plan {
    /// One month.
    Monthly,
    /// Three months.
    Quarterly,
    /// Six months.
    Semiannual,
    /// One year.
    Yearly,
}

macro_rules! wire {
    ($name:ident { $($field:ident: $ty:ty),* }) => {
        #[doc = concat!("Version 1 wire format for ", stringify!($name), ".")]
        #[derive(Serialize,Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct $name {
            $(#[doc = concat!("Wire field `", stringify!($field), "`.")]
            pub $field: $ty),*
        }
    };
}
wire!(License {
    v:u8, license_id:String, key_id:String, customer:String, clinic_name:String,
    plan:Plan, features:Vec<String>, issued_at:String, valid_from:String,
    expires_at:String, max_activations:u32, machine_id_hash:String, seed:String
});
wire!(Activation {
    license_key: String,
    machine_id_hash: String,
    app_version: String,
    os: String,
    clinic_name: String
});
wire!(Download {
    manifest_url: String,
    token: String,
    expires_in: u32
});
wire!(Activated {
    license_file: String,
    download: Download
});
wire!(Binding {
    license_id: String,
    machine_id_hash: String
});
wire!(Renewal {
    license_file: String
});
wire!(Manifest {
    v: u8,
    key_id: String,
    version: String,
    os: String,
    arch: String,
    url: String,
    size: u64,
    sha256: String,
    signature: String
});

impl Drop for License {
    fn drop(&mut self) {
        self.seed.zeroize();
    }
}
impl Drop for Activation {
    fn drop(&mut self) {
        self.license_key.zeroize();
    }
}
impl Drop for Download {
    fn drop(&mut self) {
        self.token.zeroize();
    }
}

/// Machine-readable activation errors.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivationError {
    /// Unknown or malformed key.
    InvalidKey,
    /// Subscription ended.
    Expired,
    /// Subscription revoked.
    Revoked,
    /// No activation slots remain.
    ActivationLimit,
    /// Retry later.
    RateLimited,
}
