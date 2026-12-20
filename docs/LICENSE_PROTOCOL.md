# v1 offline and activation protocol

Use HTTPS in production. See clinic-protocol for the strict JSON fields and
SPEC §8 for routes. An activation key is four groups of five uppercase
Crockford Base32 symbols separated by dashes. The sum of symbol values
times (2 × zero-based position + 1), ignoring separators, is zero modulo 32.
A valid typo check alone grants no access.

Machine binding uses lowercase SHA-256 hex over UTF-8 `clinic:v1:` followed
by the trimmed platform ID. A signed file is at most 16384 bytes. Serialize
the v1 struct in declaration order with compact UTF-8 serde_json, RFC 3339
whole-second timestamps, and standard padded Base64 for the 32-byte seed.
Encode JSON as unpadded Base64url. Sign those ASCII bytes with Ed25519.
Append a dot and the unpadded Base64url signature. Import offline responses
using the same verifier. Verification never reserializes the payload.
The manifest uses the same envelope. Its signature field covers raw
executable bytes. Compare size and lowercase SHA-256 hex before installation.

Store the 24-byte random nonce followed by XChaCha20-Poly1305 ciphertext
and tag for the 32-byte database key. Use HKDF-SHA256 with no salt, the
decoded seed as input and ASCII clinic-db-kek as info. Renewals must keep
the seed. Preserve the wrapped key and license separately from backups.
Protect the license like a secret. Local checks deter unauthorized use,
but cannot prevent copying by a privileged local user.

## Development fixture

Run `cargo run -p clinic-keygen -- NEW_DIRECTORY MACHINE_HASH` outside versioned
storage. The private key is ephemeral. Run
`cargo run -p clinic-mock-license-server -- NEW_DIRECTORY` for loopback HTTP
on port 8787. It accepts checksum-valid synthetic keys for the fixture machine
and supports activate, renew-check and deactivate. The download URL is an
inert placeholder. Do not use the fixture server or its keys for distribution.
