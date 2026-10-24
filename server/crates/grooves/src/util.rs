use rand::RngExt;
use rand::distr::Alphanumeric;
use sha2::{Digest, Sha256};

const TOKEN_LENGTH: usize = 64;
pub fn generate_session_token() -> String {
    rand::rng()
        .sample_iter(Alphanumeric)
        .take(TOKEN_LENGTH)
        .map(char::from)
        .collect()
}

pub fn hash_session_token(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}
