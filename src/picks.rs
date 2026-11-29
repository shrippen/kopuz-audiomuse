//! From AudioMuse-AI's song ids to the songs the library holds.

use std::collections::{HashMap, HashSet};

use crate::audiomuse::{AudioMuse, Error, Wait};
use crate::host::{Host, Track};

/// Songs of an album or artist that stand for it in an action.
const SAMPLE_TRACKS: usize = 4;
/// Fewer for a panel, which must leave the radio its time.
const PANEL_SAMPLES: usize = 2;
/// Neighbours asked for per sampled song.
const SIMILAR_PER_TRACK: usize = 20;

/// `count` items spread evenly over `items`, all of them when there are no more than that.
fn spread<T: Clone>(items: &[T], count: usize) -> Vec<T> {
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

/// The keys of the songs that stand for `keys` in a call of this kind.
pub fn sample(keys: &[String], wait: Wait) -> Vec<String> {
    let count = match wait {
        Wait::Panel => PANEL_SAMPLES,
        Wait::Radio | Wait::Action => SAMPLE_TRACKS,
    };

    spread(keys, count)
}

/// What AudioMuse-AI hears as close to each of `seeds`: (id, distance).
pub fn neighbours<H: Host>(
    muse: &AudioMuse<H>,
    seeds: &[String],
    wait: Wait,
) -> Result<Vec<(String, f32)>, Error> {
    let mut found = Vec::new();
    for seed in seeds {
        found.extend(muse.similar_tracks(seed, SIMILAR_PER_TRACK, wait)?);
    }

    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hits(values: &[(&str, f32)]) -> Vec<(String, f32)> {
        values
            .iter()
            .map(|(id, distance)| (id.to_string(), *distance))
            .collect()
    }

    #[test]
    fn songs_are_sampled_evenly_across_the_album() {
        let songs: Vec<u32> = (0..10).collect();
        assert_eq!(spread(&songs, 4), [0, 2, 5, 7]);
        assert_eq!(spread(&songs[..3], 4), [0, 1, 2]);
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
}
