//! When the queue runs out: songs that sound like the one that just ended.

use std::collections::HashSet;

use crate::audiomuse::{AudioMuse, Wait};
use crate::host::Host;
use crate::picks::{in_library, rank};

/// Neighbours asked for; most of them are kept, some are in `recent`.
const ASKED: usize = 50;
/// Songs handed back; kopuz asks again, seeded with the last of them.
const PICKS: usize = 25;

/// Library keys to play after `seed`, closest first, none of `recent`. Empty lets
/// kopuz's own radio go on.
pub fn radio<H: Host>(
    host: &H,
    muse: &AudioMuse<H>,
    seed: &str,
    recent: &[String],
) -> Result<Vec<String>, String> {
    let hits = muse.similar_tracks(seed, ASKED, Wait::Radio)?;
    let leave_out: HashSet<&str> = recent.iter().map(String::as_str).chain([seed]).collect();
    let ids = rank(&hits, &leave_out);

    Ok(in_library(host, &ids)?
        .into_iter()
        .map(|track| track.key)
        .take(PICKS)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Fake, keys};

    const SIMILAR: &str = include_str!("../tests/fixtures/similar-tracks.json");

    #[test]
    fn the_radio_plays_what_sounds_alike_and_the_library_has() {
        // The answer names t1 and t2; the library lacks t1.
        let fake = Fake::new(&["t2", "seed"]).route("/api/similar_tracks", 200, SIMILAR);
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
        let fake = Fake::new(&["t1", "t2"]).route("/api/similar_tracks", 200, SIMILAR);
        let muse = fake.muse();

        let picks = radio(&fake, &muse, "seed", &keys(&["t1"])).expect("picks");

        assert_eq!(picks, ["t2"]);
    }

    #[test]
    fn the_seed_never_comes_back() {
        let fake = Fake::new(&["t1", "t2"]).route(
            "/api/similar_tracks",
            200,
            include_str!("../tests/fixtures/similar-tracks.json"),
        );
        let muse = fake.muse();

        let picks = radio(&fake, &muse, "t1", &[]).expect("picks");
        assert_eq!(picks, ["t2"]);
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
