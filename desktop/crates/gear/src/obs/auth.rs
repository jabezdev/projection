use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use sha2::{Digest, Sha256};

fn hashed(parts: [&str; 2]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(parts[0]);
    hasher.update(parts[1]);
    STANDARD.encode(hasher.finalize())
}

pub fn answer(password: &str, salt: &str, challenge: &str) -> String {
    let secret = hashed([password, salt]);
    hashed([&secret, challenge])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answer_is_the_documented_double_hash() {
        let secret = STANDARD.encode(Sha256::digest(b"supersecretpasswordsalt"));
        let expected = STANDARD.encode(Sha256::digest(format!("{secret}challenge").as_bytes()));
        assert_eq!(answer("supersecretpassword", "salt", "challenge"), expected);
        assert_ne!(answer("other", "salt", "challenge"), expected);
    }
}
