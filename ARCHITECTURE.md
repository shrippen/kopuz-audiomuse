# Architecture

How this repository is meant to be built. Where the code differs today is listed under
"Known deviations". Change this file in the PR that changes the structure.

## What it does

For kopuz users who run an AudioMuse-AI server beside their library: a kopuz community
plugin (one WASM component) that lets the server decide what sounds like what. kopuz asks
it for radio songs, runs its actions and draws its panel; every answer is turned into
library songs before anything is queued or shown.

## Building blocks

| Path | Its one task |
|---|---|
| `kopuz-plugin.toml` | The manifest: what kopuz shows and allows (settings fields, actions, panels, permissions). |
| `src/lib.rs` | Entry. Reads the settings, builds the server driver, runs the setup check and hands each kopuz call to its feature. |
| `src/radio.rs` | Feature: songs to play after the one that ended. |
| `src/actions.rs` | Feature: the manifest's actions (music by description, your sound, sound-alikes, a sound path); finds songs and queues them. |
| `src/panel.rs` | Feature: the "Sounds like" panel of an album or artist, as blocks kopuz draws. |
| `src/picks.rs` | Shared rule: from the server's song ids to library songs (sample a few songs, rank the neighbours, keep what the library has). |
| `src/blurb.rs` | Shared rule: a few songs' scores as words (strongest genres, moods that stand out). Pure, calls nothing. |
| `src/audiomuse.rs` | Server driver: everything about AudioMuse-AI's HTTP (paths, JSON shapes, what a status means, how long each kind of call may wait and how many songs stand for an album in it, the sentence for each server failure). |
| `src/host.rs` | Seam to kopuz: the few things the plugin needs from it (send a request, read library tracks, set the queue) as a trait, and the one implementation that calls kopuz. |
| `src/testing.rs` | Tests only: a fake host that answers from tables and records what was sent and queued. |
| `src/limits.rs` | Tests only: proves that every kopuz call stays within kopuz's time limits, across all features. |
| `src/manifest.rs` | Tests only: proves that the action, panel and field names of the manifest are the names the code uses. |
| `tests/fixtures/` | Answers of a real AudioMuse-AI server, the input of the tests; `find-path.json` is written from the server's source instead. |
| `scripts/` | Release helpers: the marketplace index entry, the changelog section of a tag. |
| `tools/`, `RULES.md` | Synced copies from the rules repository; not edited here. |

## Layers

```
                     kopuz
                       │  open, validate, radio, run-action, render-panel
                  src/lib.rs                       entry
         ┌─────────────┼─────────────┐
     radio.rs      actions.rs     panel.rs         features
         │             │             │
         ├──▶ picks.rs, blurb.rs ◀───┤             shared rules
         │             │             │
         └──▶ audiomuse.rs ◀─────────┘             server driver
                       │ requests
                    host.rs ◀── features, picks.rs: library; actions.rs: queue
                       │                           seam to kopuz
               kopuz's host calls ──▶ network ──▶ AudioMuse-AI
```

Top calls bottom, never the other way.

- **Entry** only wires: no song logic, no server knowledge beyond building the driver and
  running its setup check.
- **Features** use the shared rules, the server driver and the host trait. They do not
  call each other; the one link is the panel's button, which names an action by its id.
- **Shared rules** hold what more than one feature needs. They never queue and never
  build a panel.
- **Server driver** is the only block that knows a path, a JSON shape, a status code or
  a timeout. It reaches the network only through the host trait, and knows nothing of
  the library or the queue.
- **Seam** is the only block that calls kopuz. It knows nothing of AudioMuse-AI. The
  blocks above may use the SDK's data types of their own call (targets, blocks), not
  its functions.
- Features and rules are generic over the host trait, so all logic runs natively against
  the fake; only `lib.rs` names the real host.
- No block puts the address or the token into a message, and no block queues a song id
  that was not checked against the library.
- Test-only blocks are never part of the shipped component.

## Where new things go

| Change | Touch |
|---|---|
| A new action | `kopuz-plugin.toml` (action), `src/actions.rs` (id, function, dispatch), a row in `src/limits.rs`, `README.md` |
| A new panel or panel block | `kopuz-plugin.toml` (panel), `src/panel.rs`, `src/limits.rs`, `README.md` |
| A new call to AudioMuse-AI | `src/audiomuse.rs` (method, statuses, wait), a real answer in `tests/fixtures/` |
| What a server status means, or its sentence | `src/audiomuse.rs` only |
| A sentence for a feature's own outcome (nothing found, not analysed) | that feature's file |
| Something new needed from kopuz | `src/host.rs` (trait and real host), `src/testing.rs` (fake); a new permission also in `kopuz-plugin.toml` and `README.md` |
| A new setting | `kopuz-plugin.toml` (field), `src/lib.rs` (key), `README.md` |
| How songs are sampled or ranked | `src/picks.rs` |
| Which genres and moods show | `src/blurb.rs` |
| A timeout, or how many songs stand for an album | `src/audiomuse.rs`; `src/limits.rs` must still pass |
| A newer kopuz SDK | `Cargo.toml`, `Cargo.lock`; `src/host.rs` and `src/lib.rs` if a call changed |

## Known deviations

- None known.
