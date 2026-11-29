# Working rules for this repository

The rules for all shrippen repositories are in `RULES.md` (writing, code, commits, bug
fixes, repository). It is a synced copy from the rules repository; do not edit it here.
This file holds only what is particular to this repository.

## AudioMuse-AI – project knowledge

A kopuz community plugin (WASM component, `wasm32-wasip2`) that connects kopuz to an
[AudioMuse-AI](https://github.com/NeptuneHub/AudioMuse-AI) server, the sonic analysis
server beside a Navidrome library. Its song ids are the library's own track keys, so an
answer is turned into library keys and nothing else. It is an integration: kopuz asks it
through `radio`, `run-action` and `render-panel`.

- `kopuz-plugin.toml` – the manifest: fields, actions, panels, permissions. Labels follow
  kopuz's own settings: short, one plain sentence of help. Permissions here must match
  the index entry (`scripts/index-entry.py`).
- `src/audiomuse.rs` – the HTTP driver for the server (paths, timeouts, JSON, error
  mapping). Nothing else knows a path or a JSON shape.
- `src/host.rs` – what the plugin needs from kopuz (library, queue), behind a trait so
  the logic runs natively against a fake.
- Error messages are English sentences in the plugin's own words. They never contain the
  address or the token.
- `smart_fade` and `transition` of AudioMuse-AI belong to the Smart mix plugin, not here.

## Depends on kopuz

`kopuz-plugin-sdk` is pinned to a commit of kopuz `master`
(`Kopuz-org/kopuz`, the plugin API 0.2 with integrations, actions, panels, `radio`,
`library` and `playback`). Raise the pin when a host API this plugin needs lands, and update
`Cargo.lock`.

## Checks

`pipx run tools/structure-check.py && cargo fmt --all -- --check && cargo clippy --workspace
--all-targets -- -D warnings && cargo test --workspace && cargo build --release --target
wasm32-wasip2` before each commit. CI runs the same on GitHub and reports `github / test`
to Gitea.

## Release

A tag `v<version>` (the manifest's version) builds `plugin.wasm` on GitHub and attaches it
with `kopuz-plugin.toml` and `index-entry.json`, the entry for `Kopuz-org/plugins`. The
`CHANGELOG.md` section of the version is required. Proposing the entry upstream is the
owner's call.

## Temporary files

`CARGO_TARGET_DIR=~/.cache/claude/kopuz-audiomuse-target`, not `/tmp`.
