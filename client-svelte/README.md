# Grooves client (SvelteKit)

Rewrite of `../client` (React) in SvelteKit, with a full UI redesign. Once this reaches feature
parity, it replaces `../client`.

```sh
npm run dev      # dev server
npm run check    # svelte-check (types)
npm run lint     # prettier --check + eslint
npm run format   # prettier --write
npm run build    # static SPA into build/
npm run gen:api  # regenerate openapi.json and src/lib/api/schema.d.ts from the server
```

The dev server runs on `http://127.0.0.1:5173`, because that's the Spotify redirect URI and the
API's CORS origin in development. Run the API from `../server` on port 4000.

## Status

Fully wired to the API, at feature parity with `../client`, plus playlist renaming. Still to do:
the switch-over (point Cloudflare Pages at this directory, build command `npm run build`, output
folder `build`), then delete `../client`.

Known issues and possible improvements are marked with `TODO` comments in the code.

## Decisions

- **SPA, no SSR.** `ssr = false` in `src/routes/+layout.ts`, `adapter-static` with
  `fallback: 'index.html'`. The session token lives in localStorage and is sent as a bearer
  header (and as the first websocket message), so a server render couldn't authenticate anyway.
- **Hosting: Cloudflare Pages.** Pages serves `index.html` for any path without a file when
  there's no top-level `404.html`, which is what makes the fallback work.
- **Data: SvelteKit built-ins** (`load`, `invalidate`), no TanStack Query.
- **Player websocket lives in the root layout**, as a shared store, because the mini player
  needs it on every page, not just `/player`.
- **Env vars** are declared in `src/env.ts` (SvelteKit 3's `defineEnvVars`) as public and
  static, and imported from `$app/env/public`: `API_URL`, `WS_URL`, `FRONTEND_URL`. Values are in
  the committed `.env.development` and `.env.production` (they're only public URLs). They were
  `VITE_*` in the React client.
- **`/callback` path must not change.** It's the redirect URI registered with Spotify.
- **Scope: feature parity only.** Plus playlist renaming, and fixing the React client's bugs:
  - OAuth `state` is now checked on `/callback` (kept in sessionStorage)
  - the token is saved under one key, `token`, the same as the React client, so people stay
    signed in across the switch
  - delete-playlist waits for the DELETE before refreshing
  - collapse state is tracked by `spotify_id`, not name
- **Albums are unique within a playlist**, and songs within an album. The server rejects
  duplicates with a `400`; search shows "Added" and won't add them. Now playing is matched by
  `playlist_id`, `album_spotify_id` and `song_spotify_id` from `PlaybackInfo`, not by names.
  - log out calls `DELETE /auth`, so the session also ends on the server
- **Optimistic edits.** `PlaylistEditor` (`src/lib/playlist.svelte.ts`) applies edits at once
  and saves in the background, one `PUT` at a time, always sending the latest playlist. A failed
  save rolls back to the last saved playlist and shows a toast.
- **Errors** show as toasts (`showError` in `src/lib/toast.svelte.ts`). A `401` from any request
  signs you out and sends you home.
- **Auth in loads:** `withApi` (`src/lib/auth.svelte.ts`) redirects home when signed out or when
  the session has expired.
- **Tooling:** TypeScript, ESLint, Prettier, svelte-check. No tests.
- **lodash** stays for `debounce` (search). Use native array methods for filtering/sorting.
- **shadcn-svelte: deferred.** Nothing so far needs a dialog or popover (delete confirmation
  is inline). If something does, use shadcn-svelte/bits-ui for behaviour only and restyle it with
  the tokens below. Its default look (zinc, Lucide, big radii, shadows) is what we're avoiding.
- SvelteKit 3 scaffold: config lives in `vite.config.ts` (no `svelte.config.js`), and `src/lib`
  is imported via the `#lib/...` subpath import **with the file extension** (`#lib/types.ts`).
  Env vars come from `$app/env/public`, not the old `$env/static/public`.

## Design

The goal is minimal but deliberate. Avoid the generic "modern app" look: no cards with shadows,
no gradients, no monospace-as-aesthetic, no Inter, no Lucide.

- **Dark only.** Tokens are in `src/routes/layout.css` (`@theme`):

  | Token                 | Value                 | Use                                                                      |
  | --------------------- | --------------------- | ------------------------------------------------------------------------ |
  | `bg`                  | `#111214`             | Page                                                                     |
  | `surface`             | `#1a1b1e`             | Left rail, search column, mini player, row hover                         |
  | `raised`              | `#24252a`             | Inputs, secondary buttons, selected playlist                             |
  | `line`                | `#2c2d32`             | Hover state of `raised`                                                  |
  | `text` / `muted`      | `#e8e6e3` / `#8a8a8e` |                                                                          |
  | `seafoam` (primary)   | `#6fd6b8`             | Main action and current selection: Play, Done, "Added" tick, focus rings |
  | `raspberry` (second.) | `#d9466f`             | Playing now (speaker icon), danger (error icon, Delete confirm)          |
  | `spotify`             | `#1db954`             | Only the Spotify sign-in button                                          |

- **Font:** Instrument Sans (variable, self-hosted via `@fontsource-variable`). Swappable in one
  place: `--font-sans`.
- Separation comes from spacing and the `bg` → `surface` → `raised` steps, not borders. 4px
  radius on art, inputs and buttons; icon-only buttons are circles. No shadows.
- **Nothing hidden behind hover.** Row actions are always visible (muted), and brighten on
  hover. Hover-only controls don't exist on touch.
- **Icons:** Remix Icon via `unplugin-icons`:
  `import PlayFill from '~icons/ri/play-fill'`. Use `-line` by default and `-fill` for
  emphasis (play buttons, now-playing). Browse at https://remixicon.com.
- **Home page copy stays as written**, scuffed on purpose. Restyle it, don't rewrite it.

### Principles

1. **Each kind of thing has one text colour everywhere.** Names (song, album, playlist) are
   `text`; artists and metadata (counts, labels, hints) are `muted`. Size and weight show
   what matters most on a screen, not colour.
2. **Accents are for fills and icons, never text.** Seafoam marks the main action and the
   current selection, raspberry marks "playing now" and danger, and Spotify green is only the
   sign-in button. The raspberry speaker icon is the only now-playing signal.
3. **Three text sizes, plus titles.** Page titles (`text-2xl`/`text-3xl`, semibold), body
   (`text-base`) for names, and small (`text-sm`) for metadata and secondary controls. The nav
   is the one exception (`md:text-lg`).
4. **Three kinds of button.** Filled button for the main action (seafoam, dark text) or a
   destructive one (raspberry); grey button (`raised`) for secondary actions; round `muted` icon
   button with a `raised` hover. Minor actions are plain `muted` text links.

### Layout

- **Desktop:** top nav, left playlist rail, main area, and a mini player bar at the bottom (hidden
  on `/player` itself).
- **Mobile:** no mini player (not worth the space). `/playlists` is the playlist list full screen,
  and `/playlists/[id]` is the playlist full screen with a back link.
- **Playlist view ("V1"):** header (click-to-rename name, album/track counts, Play, Add albums,
  expand/collapse all, delete with inline confirm). Albums are compact rows: cover, title,
  artist, track count, expand chevron, play-from-here, remove. Expanding shows the tracklist
  with per-track remove.
- **Search ("S1"):** "Add albums" opens a column to the right of the playlist on desktop and a
  full-screen sheet on mobile. It **stays open after adding**, so you can add several albums by
  one artist. Added albums show "Added" and appear in the playlist straight away. Close it with
  Done or Esc.
- **New playlist** creates "New Playlist" immediately and opens it with the name in edit mode;
  no name prompt up front.
- **Player page:** album title above the cover; below it the now-playing song and
  the artist, with icon-only prev/next album buttons on either side. **It must never scroll:**
  the page is exactly the screen's height, each text line is truncated to one line, and the
  cover takes whatever space is left (measured, not estimated).
- **Text size:** the root font size is 17px (`html` in `layout.css`), and everything is sized
  in rem, so changing it scales text, icons and spacing together.

## Structure

```
src/
  env.ts                    env var declarations
  routes/
    +layout.svelte          shell: nav, main, mini player, toasts; connects the player websocket
    +layout.ts              ssr = false
    +page.svelte            home (signed in: notes; signed out: Spotify sign-in)
    +error.svelte
    callback/               Spotify OAuth redirect: checks state, exchanges the code
    playlists/+layout.*     loads the playlist list (depends 'app:playlists'); rail + content,
                            mobile shows one or the other; remounts the page per playlist
    playlists/+page.svelte  "pick a playlist" (desktop only)
    playlists/[id]/         loads one playlist; playlist view + search column
    player/                 full-screen now playing
  lib/
    api.ts                  typed API client (openapi-fetch)
    api/schema.d.ts         generated by `npm run gen:api`, don't edit
    types.ts                aliases over the generated schemas
    auth.svelte.ts          session token, API client, withApi for loads
    spotify.ts              Spotify authorize URL and OAuth state
    player.svelte.ts        playback websocket store and player commands
    playlist.svelte.ts      PlaylistEditor (optimistic saves)
    toast.svelte.ts         toasts
    components/             Nav, MiniPlayer, PlaylistRail, AlbumRow, SearchPanel, Cover, Toaster
```
