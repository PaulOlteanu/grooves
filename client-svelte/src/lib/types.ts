import type { components } from './api/schema';

type Schemas = components['schemas'];

export type Song = Schemas['Song'];
export type Album = Schemas['Album'];
export type Playlist = Schemas['Playlist'];
export type PlaylistSummary = Schemas['PlaylistSummary'];
export type AlbumSearchResult = Schemas['AlbumSearchResult'];
export type SearchResults = Schemas['SearchResponse'];
export type PlayerCommand = Schemas['PlayerCommand'];
export type PlaybackInfo = Schemas['PlaybackInfo'];
