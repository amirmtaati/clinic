#![forbid(unsafe_code)]
//! Loopback-only development fixture for installer contract tests.
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as URL, Engine as _};
use clinic_protocol::{Activated, Activation, ActivationError, Binding, Download, Renewal};
use std::{fs, io::Read, path::Path, time::SystemTime};
use tiny_http::{Method, Response, Server};
use zeroize::Zeroizing;

struct Fixture {
    public: [u8; 32],
    file: Zeroizing<String>,
    active: bool,
}

impl Fixture {
    fn accepts(&self, machine: &str) -> bool {
        let Ok(elapsed) = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH) else {
            return false;
        };
        let Ok(now) = i64::try_from(elapsed.as_secs()) else {
            return false;
        };
        clinic_license::verify(&self.file, &[("dev", self.public)], machine, now)
            .is_ok_and(|license| license.state(now, 0, false).writable())
    }
    fn handle(&mut self, path: &str, body: &[u8]) -> Result<String, ActivationError> {
        let invalid = ActivationError::InvalidKey;
        match path {
            "/v1/activate" => {
                let input: Activation =
                    serde_json::from_slice(body).map_err(|_| ActivationError::InvalidKey)?;
                if !clinic_license::valid_key(&input.license_key) {
                    return Err(invalid);
                }
                if !self.accepts(&input.machine_id_hash) {
                    return Err(ActivationError::ActivationLimit);
                }
                let mut token = [0u8; 32];
                getrandom::fill(&mut token).map_err(|_| ActivationError::RateLimited)?;
                self.active = true;
                serde_json::to_string(&Activated {
                    license_file: self.file.to_string(),
                    download: Download {
                        manifest_url: "https://example.invalid/dev".into(),
                        token: URL.encode(token),
                        expires_in: 300,
                    },
                })
            }
            "/v1/renew-check" | "/v1/deactivate" => {
                let input: Binding =
                    serde_json::from_slice(body).map_err(|_| ActivationError::InvalidKey)?;
                if !self.active
                    || input.license_id != "development"
                    || !self.accepts(&input.machine_id_hash)
                {
                    return Err(invalid);
                }
                if path == "/v1/deactivate" {
                    self.active = false;
                    return Ok("{}".to_owned());
                }
                serde_json::to_string(&Renewal {
                    license_file: self.file.to_string(),
                })
            }
            _ => return Err(invalid),
        }
        .map_err(|_| invalid)
    }
}
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let dir = std::env::args()
        .nth(1)
        .ok_or("expected fixture directory")?;
    let path = Path::new(&dir);
    let mut fixture = Fixture {
        public: URL
            .decode(fs::read(path.join("dev.pub"))?)?
            .try_into()
            .map_err(|_| "bad fixture")?,
        file: Zeroizing::new(fs::read_to_string(path.join("license.lic"))?),
        active: false,
    };
    let server = Server::http("127.0.0.1:8787")?;
    for mut request in server.incoming_requests() {
        let mut body = Zeroizing::new(Vec::new());
        let result = if request.method() == &Method::Post
            && request.as_reader().take(16_385).read_to_end(&mut body)? <= 16_384
        {
            fixture.handle(request.url(), &body)
        } else {
            Err(ActivationError::InvalidKey)
        };
        let (status, text) = match result {
            Ok(json) => (200, json),
            Err(error) => (400, serde_json::to_string(&error)?),
        };
        let header = tiny_http::Header::from_bytes(b"Content-Type", b"application/json")
            .map_err(|()| "header")?;
        let _ = request.respond(
            Response::from_string(text)
                .with_status_code(status)
                .with_header(header),
        );
    }
    Ok(())
}
