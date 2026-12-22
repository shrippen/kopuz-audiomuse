# Changelog

## Unreleased

### New

- Add to the queue: music by description, your sound and sound-alikes can
  go to the end of the queue, so what plays goes on. The actions that
  replace the queue stay.
- Play a sound path between two songs: select two songs and AudioMuse-AI
  leads from the first to the second in small steps.

### Improved

- The radio plays at most two songs of one artist each time it fills up and
  takes the next closest songs instead.

### Fixed

- "Sounds like" shows what AudioMuse-AI answered in time. One slow answer
  used to hide the whole panel. Play sound-alikes goes on the same way.

### Note

- Builds against kopuz's master of 2026-12-22. It loads in the same kopuz
  versions as 0.1.1.

## 0.1.1 — 2026-11-29

Loads again in current kopuz. 0.1.0 was built for kopuz's first plugin
API and does not load in a kopuz with API 0.2.

### Fixed

- Builds against kopuz's master with plugin API 0.2, so the plugin loads
  in it again.

### Note

- Needs a kopuz nightly from 2026-11-30 on.
- Internal clean-up from the code audit: the "Sounds like" panel picks
  the songs it describes and the songs it searches from once.

[Compare v0.1.0...v0.1.1](https://github.com/shrippen/kopuz-audiomuse/compare/v0.1.0...v0.1.1)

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
