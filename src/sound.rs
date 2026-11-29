//! What a few songs sound like, as words: the strongest genre tags and the
//! moods that stand out.

use std::collections::HashMap;

use crate::audiomuse::Score;

const MAX_TAGS: usize = 3;
const MAX_MOODS: usize = 2;
/// A mood stands out when it beats the mean of all moods by this much; they cluster
/// near 0.5 to 0.65, so the raw numbers say nothing.
const MOOD_MARGIN: f32 = 0.04;

/// Each label's mean over `rows`, a song without it counting as zero; highest first.
fn averages<'a>(
    rows: impl Iterator<Item = &'a [(String, f32)]>,
    songs: usize,
) -> Vec<(String, f32)> {
    let mut sums: HashMap<&str, f32> = HashMap::new();
    for (label, value) in rows.flatten() {
        *sums.entry(label).or_default() += value;
    }
    let mut means: Vec<(String, f32)> = sums
        .into_iter()
        .map(|(label, sum)| (label.to_string(), sum / songs as f32))
        .collect();
    means.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    means
}

/// The strongest tags, and the moods well above the mean of all of them.
pub fn profile(scores: &[Score]) -> (Vec<String>, Vec<String>) {
    let tags = averages(
        scores.iter().map(|score| score.tags.as_slice()),
        scores.len(),
    )
    .into_iter()
    .take(MAX_TAGS)
    .map(|(label, _)| label)
    .collect();

    let moods = averages(
        scores.iter().map(|score| score.moods.as_slice()),
        scores.len(),
    );
    let mean = moods.iter().map(|(_, value)| value).sum::<f32>() / moods.len().max(1) as f32;
    let standing = moods
        .into_iter()
        .filter(|(_, value)| value - mean >= MOOD_MARGIN)
        .take(MAX_MOODS)
        .map(|(label, _)| label)
        .collect();

    (tags, standing)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(values: &[(&str, f32)]) -> Vec<(String, f32)> {
        values
            .iter()
            .map(|(label, value)| (label.to_string(), *value))
            .collect()
    }

    fn score(tags: &[(&str, f32)], moods: &[(&str, f32)]) -> Score {
        Score {
            tags: pairs(tags),
            moods: pairs(moods),
        }
    }

    const FLAT_MOODS: [(&str, f32); 6] = [
        ("danceable", 0.59),
        ("aggressive", 0.65),
        ("happy", 0.60),
        ("party", 0.61),
        ("relaxed", 0.51),
        ("sad", 0.56),
    ];

    #[test]
    fn tags_are_the_strongest_averages_and_a_missing_tag_counts_as_zero() {
        let scores = [
            score(&[("metal", 0.8), ("rock", 0.4), ("doom", 0.3)], &FLAT_MOODS),
            score(
                &[("metal", 0.6), ("sludge", 0.5), ("folk", 0.1)],
                &FLAT_MOODS,
            ),
        ];

        let (tags, _) = profile(&scores);

        // metal 0.7, rock 0.2, sludge 0.25, doom 0.15, folk 0.05
        assert_eq!(tags, ["metal", "sludge", "rock"]);
    }

    #[test]
    fn a_mood_shows_only_when_it_stands_out_from_the_mean() {
        let (_, moods) = profile(&[score(&[], &FLAT_MOODS)]);
        // mean 0.587: only aggressive (0.65) is 0.04 above it
        assert_eq!(moods, ["aggressive"]);

        let flat = [
            ("danceable", 0.55),
            ("aggressive", 0.56),
            ("happy", 0.57),
            ("party", 0.55),
            ("relaxed", 0.56),
            ("sad", 0.57),
        ];
        let (_, moods) = profile(&[score(&[], &flat)]);
        assert!(moods.is_empty());
    }

    #[test]
    fn at_most_two_moods_show_strongest_first() {
        let moods = [
            ("danceable", 0.9),
            ("aggressive", 0.8),
            ("happy", 0.7),
            ("party", 0.1),
            ("relaxed", 0.1),
            ("sad", 0.1),
        ];
        let (_, shown) = profile(&[score(&[], &moods)]);
        assert_eq!(shown, ["danceable", "aggressive"]);
    }

    #[test]
    fn moods_are_averaged_over_the_sampled_songs() {
        let calm = [
            ("danceable", 0.5),
            ("aggressive", 0.5),
            ("happy", 0.5),
            ("party", 0.5),
            ("relaxed", 0.8),
            ("sad", 0.5),
        ];
        let tense = [("aggressive", 0.9), ("relaxed", 0.2)];
        let (_, shown) = profile(&[score(&[], &calm), score(&[], &tense)]);
        // averages: aggressive 0.7, relaxed 0.5, the rest 0.25 (a missing mood counts as zero)
        assert_eq!(shown, ["aggressive", "relaxed"]);
    }
}
