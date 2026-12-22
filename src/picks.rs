//! From AudioMuse-AI's song ids to the songs the library holds.

use std::collections::{HashMap, HashSet};

use crate::audiomuse::{AudioMuse, Error, Wait};
use crate::host::{Host, Track};

/// Neighbours asked for per sampled song.
const SIMILAR_PER_TRACK: usize = 20;
/// Sound-alikes kept.
const SOUND_ALIKES: usize = 50;

/// `count` items spread evenly over `items`, all of them when there are no more than that.
pub fn sample<T: Clone>(items: &[T], count: usize) -> Vec<T> {
    if items.len() <= count {
        return items.to_vec();
    }

    (0..count)
        .map(|at| items[at * items.len() / count].clone())
        .collect()
}

/// Ids by summed closeness of their hits (id, distance), closest first, those in
/// `leave_out` dropped. An id that came first wins a tie.
pub fn rank(hits: &[(String, f32)], leave_out: &HashSet<&str>) -> Vec<String> {
    let mut at: HashMap<&str, usize> = HashMap::new();
    let mut scored: Vec<(&str, f32)> = Vec::new();
    for (id, distance) in hits {
        if leave_out.contains(id.as_str()) {
            continue;
        }

        let index = *at.entry(id).or_insert_with(|| {
            scored.push((id, 0.));
            scored.len() - 1
        });
        scored[index].1 += 1. / (1. + distance.max(0.));
    }
    scored.sort_by(|a, b| b.1.total_cmp(&a.1));

    scored.into_iter().map(|(id, _)| id.to_string()).collect()
}

/// The library's songs among `ids`, in AudioMuse-AI's order.
pub fn in_library<H: Host>(host: &H, ids: &[String]) -> Result<Vec<Track>, String> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    host.tracks(ids)
}

/// What the answers hold together. One that took too long is left out, so a single
/// slow request does not cost the others; it is an error when nothing else came.
pub fn gather<T, A: IntoIterator<Item = T>>(
    answers: impl IntoIterator<Item = Result<A, Error>>,
) -> Result<Vec<T>, Error> {
    let mut found = Vec::new();
    let mut late = false;
    for answer in answers {
        match answer {
            Err(Error::TimedOut) => late = true,
            answer => found.extend(answer?),
        }
    }
    if found.is_empty() && late {
        return Err(Error::TimedOut);
    }

    Ok(found)
}

/// What AudioMuse-AI hears as close to each of `seeds`: (id, distance).
fn neighbours<H: Host>(
    muse: &AudioMuse<H>,
    seeds: &[String],
    wait: Wait,
) -> Result<Vec<(String, f32)>, Error> {
    gather(
        seeds
            .iter()
            .map(|seed| muse.similar_tracks(seed, SIMILAR_PER_TRACK, wait)),
    )
}

/// The ids that sound most like the songs `seeds`, picked from `own`, closest
/// first, `own` left out.
pub fn sound_alikes<H: Host>(
    muse: &AudioMuse<H>,
    own: &[String],
    seeds: &[String],
    wait: Wait,
) -> Result<Vec<String>, Error> {
    let hits = neighbours(muse, seeds, wait)?;
    let leave_out: HashSet<&str> = own.iter().map(String::as_str).collect();
    let mut ids = rank(&hits, &leave_out);
    ids.truncate(SOUND_ALIKES);

    Ok(ids)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Fake, SIMILAR_TRACKS, keys};

    fn hits(values: &[(&str, f32)]) -> Vec<(String, f32)> {
        values
            .iter()
            .map(|(id, distance)| (id.to_string(), *distance))
            .collect()
    }

    #[test]
    fn songs_are_sampled_evenly_across_the_album() {
        let songs: Vec<u32> = (0..10).collect();
        assert_eq!(sample(&songs, 4), [0, 2, 5, 7]);
        assert_eq!(sample(&songs[..3], 4), [0, 1, 2]);
    }

    #[test]
    fn songs_rank_by_summed_closeness_and_leave_out_their_own() {
        let found = hits(&[
            ("own", 0.0),
            ("far", 0.9),
            ("near", 0.1),
            ("many", 0.5),
            ("many", 0.5),
            ("many", 0.5),
        ]);

        let ranked = rank(&found, &HashSet::from(["own"]));

        // three middling hits (3 / 1.5) beat one near hit (1 / 1.1)
        assert_eq!(ranked, ["many", "near", "far"]);
    }

    #[test]
    fn equal_songs_keep_the_order_they_came_in() {
        let ranked = rank(&hits(&[("b", 0.2), ("a", 0.2)]), &HashSet::new());
        assert_eq!(ranked, ["b", "a"]);
    }

    #[test]
    fn sound_alikes_leave_out_the_songs_asked_about() {
        let fake = Fake::new(&[]).route("/api/similar_tracks", 200, SIMILAR_TRACKS);
        let muse = fake.muse();

        let alikes = |own: &[&str]| sound_alikes(&muse, &keys(own), &keys(own), Wait::Action);

        assert_eq!(alikes(&["a1"]), Ok(keys(&["t1", "t2"])));
        assert_eq!(alikes(&["a1", "t1"]), Ok(keys(&["t2"])));

        // Songs of its own not asked about are left out too.
        let asked_one = sound_alikes(&muse, &keys(&["a1", "t1"]), &keys(&["a1"]), Wait::Action);
        assert_eq!(asked_one, Ok(keys(&["t2"])));
    }

    #[test]
    fn an_answer_that_takes_too_long_is_left_out_unless_nothing_else_came() {
        let late = || Err(Error::TimedOut);

        assert_eq!(gather([Ok(vec![1]), late(), Ok(vec![2])]), Ok(vec![1, 2]));
        // Nothing known for one song and no word on the other is not "nothing known".
        assert_eq!(gather([Ok(Vec::<u8>::new()), late()]), late());
        assert_eq!(gather([Ok(Vec::<u8>::new())]), Ok(Vec::new()));
        // Any other failure is told, whatever else came.
        assert_eq!(
            gather([Ok(vec![1]), Err(Error::Rejected)]),
            Err(Error::Rejected)
        );
    }
}
