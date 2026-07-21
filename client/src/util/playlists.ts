import { Album, Playlist, Song } from "../types";

export function addAlbum(playlist: Playlist, album: Album): Playlist {
  return { ...playlist, albums: [...playlist.albums, album] };
}

export function updateAlbum(
  playlist: Playlist,
  albumIndex: number,
  updatedAlbum: Album,
) {
  return {
    ...playlist,
    albums: playlist.albums.map((a, i) =>
      i === albumIndex ? updatedAlbum : a,
    ),
  };
}

export function removeAlbum(
  playlist: Playlist,
  albumIndex: number,
): Playlist {
  return {
    ...playlist,
    albums: playlist.albums.filter((_, i) => i !== albumIndex),
  };
}

export function addSong(album: Album, song: Song): Album {
  return { ...album, songs: [...album.songs, song] };
}

export function removeSong(album: Album, songIndex: number): Album {
  return {
    ...album,
    songs: album.songs.filter((_, i) => i !== songIndex),
  };
}
