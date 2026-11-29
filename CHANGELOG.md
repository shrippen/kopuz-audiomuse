# Changelog

## 0.1.1 — 2026-11-29

Builds against kopuz's own master now that the plugin APIs it uses are
merged there. Nothing changes in use.

### Note

- Internal clean-up from the code audit: the "Sounds like" panel now
  picks the songs it describes and the songs it searches from once.
## 0.1.0 — 2026-11-29

First release as a community plugin. AudioMuse-AI was part of kopuz's core
and moves out, so kopuz keeps no AudioMuse-AI login of its own.

### New

- Radio: when the queue runs out, songs that sound like the last one play
  next.
- Find music by description and Play your sound, from the command palette.
- Play sound-alikes from a track's, a selection's, an album's or an
  artist's menu.
- Sounds like on album and artist pages: genres, moods, similar artists and
  songs.

### Note

- Needs kopuz with plugin API 0.2, in the nightlies from 2026-11-29 on.
