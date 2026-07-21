export type ApiToken = string;

export type Song = {
  name: string;
  image_url: string;
  artists: string;
  spotify_id: string;
};

export type Album = {
  name: string;
  image_url: string;
  artists: string;
  songs: Song[];
};

export type Playlist = {
  name: string;
  albums: Album[];
  id: number;
};

export enum DraggableType {
  Album,
  Song,
  SearchResult,
}
