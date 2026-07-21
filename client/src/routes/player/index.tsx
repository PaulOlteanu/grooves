import { useEffect, useState } from "react";
import {
  ArrowBendDownLeft,
  ArrowBendDownRight,
  VinylRecord,
} from "@phosphor-icons/react";
import { useAuth } from "../../contexts/auth";

function PlaybackControls() {
  const { apiClient } = useAuth();

  if (!apiClient) {
    return null;
  }

  return (
    <div>
      <button
        className="w-1/2"
        onClick={() => void apiClient.sendPlayerCommand({ type: "prev_album" })}
      >
        <ArrowBendDownLeft height={32} width={32} className="mx-auto" />
      </button>
      <button
        className="w-1/2"
        onClick={() => void apiClient.sendPlayerCommand({ type: "next_album" })}
      >
        <ArrowBendDownRight height={32} width={32} className="mx-auto" />
      </button>
    </div>
  );
}

type PlaybackInfo = {
  album_name: string;
  artists: string;
  image_url: string;
  song_name: string;
};

function isPlaybackInfo(val: unknown): val is PlaybackInfo {
  const v = val as PlaybackInfo;
  return (
    v.album_name !== undefined &&
    v.artists !== undefined &&
    v.image_url !== undefined &&
    v.song_name !== undefined
  );
}

export default function Player() {
  const { apiClient, token } = useAuth();

  const [playerState, setPlaybackInfo] = useState<PlaybackInfo | null>(null);

  const setPlayerState = (data_str: string) => {
    if (!data_str) {
      setPlaybackInfo(null);
      return;
    }

    const data: unknown = JSON.parse(data_str);
    if (data === null || isPlaybackInfo(data)) {
      setPlaybackInfo(data);
    }
  };

  useEffect(() => {
    if (!token) {
      return;
    }

    const MIN_RECONNECT_DELAY_MS = 1000;
    const MAX_RECONNECT_DELAY_MS = 30000;

    let socket: WebSocket | null = null;
    let reconnectTimeout: ReturnType<typeof setTimeout> | undefined;
    let attempt = 0;
    let stopped = false;

    const connect = () => {
      socket = new WebSocket(`${import.meta.env.VITE_WS_URL}/player`);

      socket.onopen = () => {
        attempt = 0;
        socket?.send(token);
      };

      socket.onmessage = (e) => setPlayerState(e.data as string);

      socket.onclose = () => {
        if (stopped) {
          return;
        }

        setPlaybackInfo(null);

        const delay = Math.min(
          MIN_RECONNECT_DELAY_MS * 2 ** attempt,
          MAX_RECONNECT_DELAY_MS,
        );
        attempt += 1;
        reconnectTimeout = setTimeout(connect, delay);
      };
    };

    connect();

    return () => {
      stopped = true;
      clearTimeout(reconnectTimeout);
      socket?.close();
    };
  }, [token]);

  if (!apiClient || !token) {
    return null;
  }

  if (playerState) {
    return (
      <div className="mx-auto">
        <div className="text-center">
          <h1 className="text-2xl font-bold">{playerState.album_name}</h1>
        </div>

        <div className="max-h-[75%] flex">
          {playerState.image_url ? (
            <img
              src={playerState.image_url || undefined}
              className="max-h-full max-w-full object-contain mh-auto"
            />
          ) : (
            <VinylRecord size="100%" />
          )}
        </div>

        <div className="text-center mt-2">
          <p>{playerState.song_name}</p>
          <p>{playerState.artists}</p>
        </div>

        <div className="mt-3 w-full">
          <div className="mx-auto max-w-sm">
            <PlaybackControls />
          </div>
        </div>
      </div>
    );
  } else {
    return <div>Nothing is playing</div>;
  }
}
