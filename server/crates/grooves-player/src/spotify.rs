use std::sync::Arc;

use rspotify::sync::Mutex;
use rspotify::{AuthCodeSpotify, Config, Credentials, OAuth, Token, scopes};

/// Builds Spotify clients that share the app's credentials and OAuth settings
#[derive(Clone)]
pub struct SpotifyClients {
    creds: Credentials,
    oauth: OAuth,
}

impl SpotifyClients {
    pub fn new(client_id: &str, client_secret: &str, redirect_uri: String) -> Self {
        let scopes = scopes!(
            "user-read-currently-playing",
            "user-modify-playback-state",
            "user-read-playback-state",
            "playlist-read-private",
            "user-read-private"
        );

        Self {
            creds: Credentials::new(client_id, client_secret),
            oauth: OAuth {
                scopes,
                redirect_uri,
                ..Default::default()
            },
        }
    }

    /// A client without any token, used to exchange an authorization code
    pub fn unauthenticated(&self) -> AuthCodeSpotify {
        let config = Config {
            token_refreshing: true,
            ..Default::default()
        };

        AuthCodeSpotify::with_config(self.creds.clone(), self.oauth.clone(), config)
    }

    // TODO: This makes no sense, we need to store the scopes with the token
    pub fn with_token(&self, mut token: Token) -> AuthCodeSpotify {
        token.scopes = self.oauth.scopes.clone();

        let mut client = self.unauthenticated();
        client.token = Arc::new(Mutex::new(Some(token)));
        client
    }
}
