# AudioMuse-AI

A [kopuz](https://kopuz.moe) plugin that connects kopuz to an
[AudioMuse-AI](https://github.com/NeptuneHub/AudioMuse-AI) server, the sonic
analysis server beside a Navidrome library. What sounds like what is its
call, not tags or play counts.

- **Radio:** when the queue runs out, songs that sound like the one that
  just ended play next, at most two of one artist per refill.
- **Find music by description…** (command palette): type "calm piano for
  reading" and the matching songs replace the queue.
- **Play your sound** (command palette): songs that fit the listening
  profile AudioMuse-AI holds for you. Not behind a Jellyfin library, where
  AudioMuse-AI asks for a user the plugin cannot name.
- **Play sound-alikes** (a track's or selection's menu, an album's, an
  artist's): the songs that sound like those.
- **Add … to the queue:** each of these three also comes as an action that
  puts the songs at the end of the queue instead of replacing it.
- **Play a sound path between two songs** (the menu of two selected songs):
  up to 25 songs that lead from one to the other in small steps of sound. In
  the library it starts at the song you selected first, everywhere else at the
  upper one.
- **Sounds like** (album and artist pages): the strongest genres and moods,
  artists that sound alike, songs that sound alike, and a button to play
  them. Nothing shows for songs AudioMuse-AI has not analysed yet.

Songs AudioMuse-AI names that the library lacks are dropped.

## Install

In kopuz, open **Settings → Plugins**, find **AudioMuse-AI** and install it.
Then turn it on under **Settings → Connectivity** and fill in:

| Setting | What it is |
|---|---|
| Address | Where AudioMuse-AI answers, such as `http://audiomuse.local:8000` |
| API token | Optional, for a server that asks for one |

kopuz checks that the server answers and takes the token before it keeps
them.

It needs kopuz with plugin API 0.2 and AudioMuse-AI's song ids to be the
library's track keys, as they are for a Navidrome library.

## Permissions

- `network = ["$server"]`: only the address you enter.
- `library = "read"`: to keep only songs the library has, and to read an
  album's or artist's songs.
- `playback = "control"`: to queue what it finds.

## Build

```sh
cargo test --workspace
cargo build --release --target wasm32-wasip2
```

`src/audiomuse.rs` is the server's HTTP and JSON; `src/host.rs` is what the
plugin takes from kopuz, behind a trait so the tests run against a fake. More
in [ARCHITECTURE.md](ARCHITECTURE.md).

To build against a kopuz checkout that is not released yet, point the SDK at
it in `.cargo/config.toml` (not committed):

```toml
[patch."https://github.com/Kopuz-org/kopuz"]
kopuz-plugin-sdk = { path = "../kopuz/daemon/plugins/sdk" }
```

## License

[EUPL-1.2](LICENSE), like kopuz.
