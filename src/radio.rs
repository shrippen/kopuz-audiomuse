//! When the queue runs out: songs that sound like the one that just ended.

use std::collections::{HashMap, HashSet};

use crate::audiomuse::{AudioMuse, Wait};
use crate::host::{Host, Track};
use crate::picks::{in_library, rank};

/// Neighbours asked for; most of them are kept, some are in `recent`.
const ASKED: usize = 50;
/// Songs handed back; kopuz asks again, seeded with the last of them.
const PICKS: usize = 25;
/// Songs of one artist among them. AudioMuse-AI itself allows 3 unless told otherwise,
/// so the 50 asked for still fill the picks.
const PER_ARTIST: usize = 2;

/// `tracks` in their order without an artist's songs past the first `PER_ARTIST`.
/// Songs that name no artist are all kept.
fn spread(tracks: Vec<Track>) -> Vec<Track> {
    let mut held: HashMap<String, usize> = HashMap::new();
    tracks
        .into_iter()
        .filter(|track| {
            if track.artist.is_empty() {
                return true;
            }

            let count = held.entry(track.artist.clone()).or_default();
            *count += 1;
            *count <= PER_ARTIST
        })
        .collect()
}

/// Library keys to play after `seed`, closest first, none of `recent` and few of any
/// one artist. Empty lets kopuz's own radio go on.
pub fn radio<H: Host>(
    host: &H,
    muse: &AudioMuse<H>,
    seed: &str,
    recent: &[String],
) -> Result<Vec<String>, String> {
    let hits = muse.similar_tracks(seed, ASKED, Wait::Radio)?;
    let leave_out: HashSet<&str> = recent.iter().map(String::as_str).chain([seed]).collect();
    let ids = rank(&hits, &leave_out);

    Ok(spread(in_library(host, &ids)?)
        .into_iter()
        .map(|track| track.key)
        .take(PICKS)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Fake, SIMILAR_TRACKS, keys};

    #[test]
    fn the_radio_plays_what_sounds_alike_and_the_library_has() {
        // The answer names t1 and t2; the library lacks t1.
        let fake = Fake::new(&["t2", "seed"]).route("/api/similar_tracks", 200, SIMILAR_TRACKS);
        let muse = fake.muse();

        let picks = radio(&fake, &muse, "seed", &[]).expect("picks");

        assert_eq!(picks, ["t2"]);
        assert_eq!(
            fake.sent()[0].query,
            [("item_id".into(), "seed".into()), ("n".into(), "50".into())]
        );
    }

    #[test]
    fn what_is_queued_already_is_left_out() {
        let fake = Fake::new(&["t1", "t2"]).route("/api/similar_tracks", 200, SIMILAR_TRACKS);
        let muse = fake.muse();

        let picks = radio(&fake, &muse, "seed", &keys(&["t1"])).expect("picks");

        assert_eq!(picks, ["t2"]);
    }

    #[test]
    fn the_seed_never_comes_back() {
        let fake = Fake::new(&["t1", "t2"]).route("/api/similar_tracks", 200, SIMILAR_TRACKS);
        let muse = fake.muse();

        let picks = radio(&fake, &muse, "t1", &[]).expect("picks");
        assert_eq!(picks, ["t2"]);
    }

    #[test]
    fn an_artist_plays_twice_at_most_and_the_next_songs_move_up() {
        // Closest first: 40 songs of Ada, then 40 of as many artists.
        let ids: Vec<String> = (0..80).map(|at| format!("s{at}")).collect();
        let hits: Vec<String> = ids
            .iter()
            .enumerate()
            .map(|(at, id)| format!(r#"{{"item_id":"{id}","distance":{}}}"#, at as f32 / 100.))
            .collect();
        let library: Vec<&str> = ids.iter().map(String::as_str).collect();
        let mut fake =
            Fake::new(&library).route("/api/similar_tracks", 200, &format!("[{}]", hits.join(",")));
        for (at, id) in ids.iter().enumerate() {
            let artist = if at < 40 {
                "Ada".into()
            } else {
                format!("Artist {at}")
            };
            fake = fake.track_artist(id, &artist);
        }

        let picks = radio(&fake, &fake.muse(), "seed", &[]).expect("picks");

        assert_eq!(picks.len(), PICKS);
        assert_eq!(picks[..4], ["s0", "s1", "s40", "s41"]);
    }

    #[test]
    fn songs_without_an_artist_are_not_taken_for_one_artists() {
        let fake = Fake::new(&["s0", "s1", "s2"]).route(
            "/api/similar_tracks",
            200,
            r#"[{"item_id":"s0","distance":0.1},{"item_id":"s1","distance":0.2},{"item_id":"s2","distance":0.3}]"#,
        );

        let picks = radio(&fake, &fake.muse(), "seed", &[]).expect("picks");

        assert_eq!(picks, ["s0", "s1", "s2"]);
    }

    #[test]
    fn a_song_the_server_does_not_know_leaves_kopuzs_own_radio_to_go_on() {
        let fake = Fake::new(&["t1"]);
        let muse = fake.muse();

        assert_eq!(radio(&fake, &muse, "t1", &[]), Ok(Vec::new()));
    }

    #[test]
    fn a_server_that_is_down_is_a_sentence_without_its_address() {
        let fake = Fake::new(&[]).down();
        let muse = fake.muse();

        let error = radio(&fake, &muse, "t1", &[]).expect_err("down");
        assert!(error.starts_with("AudioMuse-AI did not answer"), "{error}");
        assert!(!error.contains("muse.test"), "{error}");
    }
}
