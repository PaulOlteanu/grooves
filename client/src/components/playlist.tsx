import {
  X,
  Play,
  CaretRight,
  CaretDown,
  ArrowsInLineVertical,
  ArrowsOutLineVertical,
} from "@phosphor-icons/react";
import { useAuth } from "../contexts/auth";
import usePlaylist from "../hooks/usePlaylist";
import type { Album, Song as SongT, Playlist as PlaylistT } from "../types";
import { removeAlbum, removeSong, updateAlbum } from "../util/playlists";
import { useEffect, useState } from "react";

function Song({
  song,
  onDelete,
}: {
  song: SongT;
  onDelete: (event: React.MouseEvent<HTMLButtonElement>) => void;
}) {
  // TODO: Some kind of padding on these
  return (
    <div className="group hover:bg-neutral-600/20 rounded flex">
      <li className="flex-grow truncate py-2">{song.name}</li>

      <button
        type="button"
        className="hidden group-hover:inline-block align-center float-right"
        onClick={onDelete}
      >
        <X size={18} className="items-center" />
      </button>
    </div>
  );
}

function AlbumItem({
  album,
  collapsed,
  toggleCollapse,
  onDelete,
  onUpdate,
  onPlay,
}: {
  album: Album;
  onDelete: () => void;
  collapsed: boolean;
  toggleCollapse: () => void;
  onUpdate: (updatedAlbum: Album) => void;
  onPlay: () => void;
}) {
  const songs = album.songs.map((s, i) => {
    const onDelete = () => {
      const updatedAlbum = removeSong(album, i);
      onUpdate(updatedAlbum);
    };

    return <Song song={s} key={s.name} onDelete={onDelete} />;
  });

  // TODO: a placeholder image
  // TODO: album cover change into play button on hover
  const padding = collapsed ? "pb-4" : "pb-2";
  return (
    <div className={"first:pt-0 last:pb-0 pt-4 " + padding}>
      <div className={"flex group"}>
        <img
          className="h-20 w-20"
          height={20}
          width={20}
          src={album.image_url || ""}
          alt=""
        />

        <div className="flex-grow px-2">
          <h2 className="text-2xl line-clamp-1 whitespace-pre-line">
            {album.name}
          </h2>
          <p className="line-clamp-1 whitespace-pre-line">{album.artists}</p>
        </div>

        <div className="flex-shrink-0 space-x-1">
          <button type="button" onClick={toggleCollapse}>
            {collapsed ? <CaretRight size={24} /> : <CaretDown size={24} />}
          </button>

          <button type="button" onClick={onPlay}>
            <Play size={24} />
          </button>

          <button type="button" onClick={onDelete}>
            <X size={24} />
          </button>
        </div>
      </div>

      {collapsed ? null : (
        <ol className="list-decimal list-inside pt-2">{songs}</ol>
      )}
    </div>
  );
}

type Collapsed = {
  [key: string]: boolean;
};

export default function Playlist({ playlist }: { playlist: PlaylistT }) {
  const { updatePlaylistMutation } = usePlaylist(playlist.id);
  const { apiClient } = useAuth();
  const [collapsed, setCollapsed] = useState<Collapsed>(() => {
    return playlist.albums.reduce(
      (acc, album) => ({ ...acc, [album.name]: false }),
      {},
    );
  });

  // TODO: Probably don't need useeffect
  useEffect(() => {
    setCollapsed({
      ...playlist.albums.reduce(
        (acc, album) => ({ ...acc, [album.name]: false }),
        {},
      ),
      ...collapsed,
    });
  }, [playlist]);

  if (!apiClient) {
    return null;
  }

  const albums = playlist.albums.map((a, i) => {
    const onDelete = () => {
      const updatedPlaylist = removeAlbum(playlist, i);
      updatePlaylistMutation.mutate(updatedPlaylist);
    };

    const onUpdate = (updatedAlbum: Album) => {
      const updatedPlaylist = updateAlbum(playlist, i, updatedAlbum);
      updatePlaylistMutation.mutate(updatedPlaylist);
    };

    const onPlay = () => {
      const playAlbum = {
        type: "play" as const,
        playlist_id: playlist.id,
        album_index: i,
      };

      void apiClient.sendPlayerCommand(playAlbum);
    };

    const toggleCollapse = () => {
      const next = { ...collapsed, [a.name]: !collapsed[a.name] };

      setCollapsed(next);
    };

    return (
      <AlbumItem
        album={a}
        key={a.name}
        collapsed={collapsed[a.name]}
        toggleCollapse={toggleCollapse}
        onDelete={onDelete}
        onUpdate={onUpdate}
        onPlay={onPlay}
      />
    );
  });

  const playPlaylist = {
    type: "play" as const,
    playlist_id: playlist.id,
  };

  const collapseAll = () => {
    setCollapsed(
      playlist.albums.reduce(
        (acc, album) => ({ ...acc, [album.name]: true }),
        {},
      ),
    );
  };

  const expandAll = () => {
    setCollapsed(
      playlist.albums.reduce(
        (acc, album) => ({ ...acc, [album.name]: false }),
        {},
      ),
    );
  };

  return (
    <div className="h-full max-h-full w-full overflow-auto">
      <div className="items-center">
        <div className="text-center py-1 px-4">
          <span className="text-2xl font-bold">{playlist.name}</span>

          <button
            onClick={() => void apiClient.sendPlayerCommand(playPlaylist)}
            className="float-right inline-block"
          >
            <Play size={32} />
          </button>
        </div>

        <div className="flex underline pb-2">
          <button onClick={expandAll} className="flex-grow">
            <ArrowsOutLineVertical
              size={20}
              className="items-center inline-block mr-2"
            />

            <span>Expand All</span>
          </button>

          <button onClick={collapseAll} className="flex-grow">
            <ArrowsInLineVertical
              size={20}
              className="items-center inline-block mr-2"
            />

            <span>Collapse All</span>
          </button>
        </div>
      </div>

      <hr className="mx-4" />

      <div className="w-full p-4 divide-y">{albums}</div>
    </div>
  );
}
