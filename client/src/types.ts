export type ApiToken = string;

export type Song = {
  name: string;
  artists: string;
  spotify_id: string;
};

export type Album = {
  name: string;
  image_url: string;
  artists: string;
  spotify_id: string;
  original_songs: string[];
  songs: Song[];
};

export type Playlist = {
  name: string;
  albums: Album[];
  id: number;
};

export type PlaylistSummary = {
  id: number;
  name: string;
};
