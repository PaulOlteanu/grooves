use rand::RngExt;
use rand::distr::Alphanumeric;

pub mod spotify;

const TOKEN_LENGTH: usize = 64;
pub fn generate_session_token() -> String {
    rand::rng()
        .sample_iter(Alphanumeric)
        .take(TOKEN_LENGTH)
        .map(char::from)
        .collect()
}
