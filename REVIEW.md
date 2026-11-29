# Review guide

Every PR is reviewed before it is merged (skill `pr-review`): by a new Claude agent of the
type `reviewer`, or `reviewer-leicht` for short text changes, and PR-Agent on `/review`.
The reviewer gets the PR's intent, its diff, the repository and this file. The owner does
not read code; this review is the second reader.

## What failure looks like here

- **A wrong song queues:** a key that is not a library key, a seed or a `recent` track
  coming back from the radio, the order of AudioMuse-AI's answer lost, the queue replaced
  by an action that should append (or the other way round).
- **It leaks:** the address or the token in a message, a log line or a panel.
- **A panel shows something it should not:** a heading with nothing under it, a profile
  when AudioMuse-AI has not analysed the songs, a panel instead of nothing when the
  server is down.
- **It stalls kopuz:** a call past kopuz's own limits (the radio waits at most 10 s), a
  loop over many songs with one request each.
- **It breaks on a real answer:** a field that is `null` or missing in a real AudioMuse-AI
  answer (see the fixtures in the tests), a status the driver maps to the wrong sentence
  (401 and 403 token; 404 not offered, and 400 for the text search and the
  fingerprint; 503 from the text search not analysed yet).
- **It asks for more:** a new permission in `kopuz-plugin.toml` without saying why.

## What to check in particular

- A bug fix comes with a test that failed before.
- Everything about AudioMuse-AI's HTTP stays in `src/audiomuse.rs`.
- Settings: short labels, one plain sentence of help.
- Nothing here that kopuz should hold instead, and nothing in kopuz that this plugin should.

## Skip

- `RULES.md` and `tools/structure-check.py` (synced copies).

## How to report

- Every finding names file and line and what goes wrong. No guess without evidence.
- Each finding gets one label: **Wichtig** (one of the failures above, or a broken rule),
  **Kleinigkeit** (worth fixing, does not block) or **Bestand** (was there before).
