use std::path::Path;
use std::sync::Arc;

use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use tokio_rustls::TlsAcceptor;

const CERT: &str = "live-sender-cert.der";
const KEY: &str = "live-sender-key.der";

#[derive(Clone)]
pub struct Identity {
    cert: Vec<u8>,
    key: Vec<u8>,
}

impl Identity {
    pub fn load_or_create(dir: &Path, names: Vec<String>) -> anyhow::Result<Identity> {
        if let (Ok(cert), Ok(key)) = (std::fs::read(dir.join(CERT)), std::fs::read(dir.join(KEY))) {
            return Ok(Identity { cert, key });
        }
        let made = rcgen::generate_simple_self_signed(names)?;
        let identity = Identity { cert: made.cert.der().to_vec(), key: made.key_pair.serialize_der() };
        std::fs::create_dir_all(dir)?;
        std::fs::write(dir.join(CERT), &identity.cert)?;
        std::fs::write(dir.join(KEY), &identity.key)?;
        Ok(identity)
    }

    pub fn temporary(names: Vec<String>) -> anyhow::Result<Identity> {
        let made = rcgen::generate_simple_self_signed(names)?;
        Ok(Identity { cert: made.cert.der().to_vec(), key: made.key_pair.serialize_der() })
    }

    pub fn acceptor(&self) -> anyhow::Result<TlsAcceptor> {
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let config = rustls::ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()?
            .with_no_client_auth()
            .with_single_cert(vec![CertificateDer::from(self.cert.clone())], PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(self.key.clone())))?;
        Ok(TlsAcceptor::from(Arc::new(config)))
    }
}
