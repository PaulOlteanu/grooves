use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct SearchQuery {
    /// Album search query
    pub q: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SearchResponse {
    pub albums: Vec<AlbumSearchResult>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AlbumSearchResult {
    pub name: String,
    /// Spotify album ID
    pub spotify_id: String,
    pub image_url: String,
}
