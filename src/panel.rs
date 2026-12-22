//! "Sounds like" on an album's or artist's page.

use std::collections::HashSet;

use kopuz_plugin_sdk::integration::{Block, PanelAction, PanelTarget};

use crate::actions::ALIKES;
use crate::audiomuse::{AudioMuse, Error, PANEL_SAMPLES, Score, Wait};
use crate::blurb::blurb;
use crate::host::{Host, Track};
use crate::picks::{gather, in_library, sample, sound_alikes};

pub const SOUNDS_LIKE: &str = "sounds-like";

/// The list shows the first few sound-alikes, the artists come from all.
const SHOWN_TRACKS: usize = 10;
const SHOWN_ARTISTS: usize = 5;
const BUTTON: &str = "Play sound-alikes";

fn text(label: &str, words: &[String]) -> Option<Block> {
    if words.is_empty() {
        return None;
    }

    Some(Block::Text(format!("{label}: {}", words.join(", "))))
}

/// The artists of `alike`, first come first, other than the page's own.
fn alike_artists(alike: &[Track], own: &HashSet<&str>) -> Vec<String> {
    let mut artists: Vec<String> = Vec::new();
    for track in alike {
        let new = !track.artist.is_empty()
            && !own.contains(track.artist.as_str())
            && !artists.contains(&track.artist);
        if new {
            artists.push(track.artist.clone());
        }
    }
    artists.truncate(SHOWN_ARTISTS);

    artists
}

pub fn render<H: Host>(
    host: &H,
    muse: &AudioMuse<H>,
    id: &str,
    target: PanelTarget,
) -> Result<Vec<Block>, String> {
    if id != SOUNDS_LIKE {
        return Err(format!("This plugin has no panel {id}."));
    }

    let tracks = match target {
        PanelTarget::Album(album) => host.album_tracks(&album)?,
        PanelTarget::Artist(artist) => host.artist_tracks(&artist)?,
        PanelTarget::Track(_) => return Ok(Vec::new()),
    };
    let own_keys: Vec<String> = tracks.iter().map(|track| track.key.clone()).collect();
    let own_artists: HashSet<&str> = tracks.iter().map(|track| track.artist.as_str()).collect();
    let sampled = sample(&own_keys, PANEL_SAMPLES);

    let scores: Vec<Score> = gather(sampled.iter().map(|key| muse.score(key, Wait::Panel)))?;
    // Nothing to say about songs AudioMuse-AI has not analysed.
    if scores.is_empty() {
        return Ok(Vec::new());
    }

    // The genres and moods are worth showing without the sound-alikes.
    let ranked = match sound_alikes(muse, &own_keys, &sampled, Wait::Panel) {
        Err(Error::TimedOut) => Vec::new(),
        answer => answer?,
    };
    let alike = in_library(host, &ranked)?;

    let (tags, moods) = blurb(&scores);
    let artists = alike_artists(&alike, &own_artists);

    let mut blocks: Vec<Block> = [
        text("Genres", &tags),
        text("Mood", &moods),
        text("Sound-alike artists", &artists),
    ]
    .into_iter()
    .flatten()
    .collect();
    if alike.is_empty() {
        return Ok(blocks);
    }

    let shown = alike.into_iter().take(SHOWN_TRACKS).map(|track| track.key);
    blocks.push(Block::Tracks(shown.collect()));
    blocks.push(Block::Action(PanelAction {
        label: BUTTON.to_string(),
        action: ALIKES.to_string(),
    }));

    Ok(blocks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Fake, SCORE_MOODS, SIMILAR_TRACKS, keys};

    fn known() -> Fake {
        Fake::new(&["a1", "a2", "t1", "t2"])
            .track_artist("a1", "Ada")
            .track_artist("a2", "Ada")
            .track_artist("t1", "Boris")
            .track_artist("t2", "Ada")
            .album("album", &["a1", "a2"])
            .artist_songs("ada", &["a1", "a2"])
            .route("/external/get_score", 200, SCORE_MOODS)
            .route("/api/similar_tracks", 200, SIMILAR_TRACKS)
    }

    #[test]
    fn an_album_shows_its_sound_its_alike_artists_and_tracks_and_a_button() {
        let fake = known();
        let muse = fake.muse();

        let blocks = render(
            &fake,
            &muse,
            SOUNDS_LIKE,
            PanelTarget::Album("album".into()),
        );

        assert_eq!(
            blocks,
            Ok(vec![
                Block::Text("Genres: metal, rock".into()),
                Block::Text("Mood: aggressive".into()),
                Block::Text("Sound-alike artists: Boris".into()),
                Block::Tracks(keys(&["t1", "t2"])),
                Block::Action(PanelAction {
                    label: "Play sound-alikes".into(),
                    action: ALIKES.into(),
                }),
            ])
        );
    }

    #[test]
    fn an_artist_page_gets_the_same_panel() {
        let fake = known();
        let muse = fake.muse();

        let blocks =
            render(&fake, &muse, SOUNDS_LIKE, PanelTarget::Artist("ada".into())).expect("blocks");

        assert_eq!(blocks.len(), 5);
    }

    #[test]
    fn songs_the_server_has_not_analysed_leave_the_panel_empty() {
        let fake = Fake::new(&["a1"]).album("album", &["a1"]);
        let muse = fake.muse();

        let blocks = render(
            &fake,
            &muse,
            SOUNDS_LIKE,
            PanelTarget::Album("album".into()),
        );

        assert_eq!(blocks, Ok(Vec::new()));
    }

    #[test]
    fn an_album_blurb_without_sound_alikes_has_no_tracks_and_no_button() {
        let fake = Fake::new(&["a1"]).album("album", &["a1"]).route(
            "/external/get_score",
            200,
            SCORE_MOODS,
        );
        let muse = fake.muse();

        let blocks = render(
            &fake,
            &muse,
            SOUNDS_LIKE,
            PanelTarget::Album("album".into()),
        )
        .expect("blocks");

        assert_eq!(blocks.len(), 2);
        assert!(blocks.iter().all(|block| matches!(block, Block::Text(_))));
    }

    /// The requests of a panel for two songs, in order: a score each, then a
    /// neighbour search each.
    const SECOND_SCORE: usize = 2;
    const FIRST_SEARCH: usize = 3;
    const SECOND_SEARCH: usize = 4;

    fn drawn(fake: &Fake) -> Result<Vec<Block>, String> {
        let album = PanelTarget::Album("album".into());
        render(fake, &fake.muse(), SOUNDS_LIKE, album)
    }

    #[test]
    fn one_answer_that_takes_too_long_costs_only_itself() {
        let whole = drawn(&known());

        assert_eq!(drawn(&known().late(&[SECOND_SCORE])), whole);
        assert_eq!(drawn(&known().late(&[SECOND_SEARCH])), whole);
    }

    #[test]
    fn searches_that_all_take_too_long_leave_the_genres_and_moods() {
        let blocks = drawn(&known().late(&[FIRST_SEARCH, SECOND_SEARCH]));

        assert_eq!(
            blocks,
            Ok(vec![
                Block::Text("Genres: metal, rock".into()),
                Block::Text("Mood: aggressive".into()),
            ])
        );
    }

    #[test]
    fn a_server_too_slow_for_every_score_is_an_error() {
        assert_eq!(
            drawn(&known().slow()),
            Err("AudioMuse-AI took too long to answer.".into())
        );
    }

    #[test]
    fn the_songs_described_are_the_songs_whose_alikes_are_shown() {
        let album = ["b1", "b2", "b3", "b4", "b5", "b6", "b7", "b8"];
        let fake = Fake::new(&album)
            .album("big", &album)
            .route("/external/get_score", 200, SCORE_MOODS)
            .route("/api/similar_tracks", 200, SIMILAR_TRACKS);
        let muse = fake.muse();

        render(&fake, &muse, SOUNDS_LIKE, PanelTarget::Album("big".into())).expect("blocks");

        // Which songs each kind of request asked about, e.g. ["b1", "b5"].
        let asked = |path: &str, key: &str| -> Vec<String> {
            fake.sent()
                .iter()
                .filter(|request| request.url.ends_with(path))
                .flat_map(|request| request.query.iter())
                .filter(|(name, _)| name == key)
                .map(|(_, value)| value.clone())
                .collect()
        };
        let described = asked("/external/get_score", "id");
        assert!(!described.is_empty());
        assert_eq!(described, asked("/api/similar_tracks", "item_id"));
    }

    #[test]
    fn the_track_tab_and_an_unknown_panel_are_not_ours() {
        let fake = known();
        let muse = fake.muse();

        assert_eq!(
            render(&fake, &muse, SOUNDS_LIKE, PanelTarget::Track("a1".into())),
            Ok(Vec::new())
        );
        assert!(render(&fake, &muse, "nope", PanelTarget::Album("album".into())).is_err());
    }

    #[test]
    fn the_button_carries_the_label_of_the_action_it_runs() {
        use crate::manifest::{ACTION_TABLE, values};

        let ids = values(ACTION_TABLE, "id");
        let labels = values(ACTION_TABLE, "label");
        let at = ids.iter().position(|id| id == ALIKES).expect("action");

        assert_eq!(labels[at], BUTTON);
    }
}
