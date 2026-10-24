import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useAuth } from "../contexts/auth";
import { Playlist, PlaylistSummary } from "../types";

export default function usePlaylist(id: number) {
  const queryClient = useQueryClient();
  const { apiClient } = useAuth();

  const {
    isLoading,
    isError,
    data: playlist,
  } = useQuery({
    queryKey: ["playlist", id],
    queryFn: async () => {
      if (!apiClient) {
        return Promise.reject(new Error("no api client"));
      } else {
        return await apiClient.getPlaylist(id);
      }
    },
    retry: false,
    refetchOnWindowFocus: false,
  });

  const updatePlaylistMutation = useMutation({
    mutationFn: (playlist: Playlist) => {
      if (!apiClient) {
        return Promise.reject(new Error("no api client"));
      } else {
        return apiClient.updatePlaylist(playlist);
      }
    },
    onSuccess: (playlist: Playlist) => {
      void queryClient.invalidateQueries({
        queryKey: ["playlist", playlist.id],
      });
    },
  });

  const deletePlaylistMutation = useMutation({
    mutationFn: (playlist: PlaylistSummary) => {
      if (!apiClient) {
        return Promise.reject(new Error("no api client"));
      } else {
        void apiClient.deletePlaylist(playlist.id);
        return new Promise<number>((resolve) => resolve(playlist.id));
      }
    },
    onSuccess: (playlist_id: number) => {
      void queryClient.invalidateQueries({
        queryKey: ["playlists"],
      });
      void queryClient.invalidateQueries({
        queryKey: ["playlist", playlist_id],
      });
    },
  });

  return {
    isLoading,
    isError,
    playlist,
    updatePlaylistMutation,
    deletePlaylistMutation,
  };
}
