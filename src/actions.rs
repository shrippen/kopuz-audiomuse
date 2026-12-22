//! The manifest's actions: music by description, your sound, sound-alikes, a sound path.

use kopuz_plugin_sdk::integration::ActionTarget;

use crate::audiomuse::{ACTION_SAMPLES, AudioMuse, Wait};
use crate::host::{Host, Queue};
use crate::picks::{in_library, sample, sound_alikes};

pub const DESCRIBE: &str = "describe";
pub const DESCRIBE_APPEND: &str = "describe-append";
pub const SOUND: &str = "sound";
pub const SOUND_APPEND: &str = "sound-append";
pub const ALIKES: &str = "alikes";
pub const ALIKES_APPEND: &str = "alikes-append";
pub const PATH: &str = "path";

/// Songs a text search asks for.
const DESCRIBE_LIMIT: usize = 50;
/// Songs a listening-profile pick asks for.
const FINGERPRINT_COUNT: usize = 50;
/// Songs of a path, both ends among them; AudioMuse-AI's own default.
const PATH_STEPS: usize = 25;
const PICK_TWO: &str = "Select exactly two songs, the start and the end of the path.";

fn songs(count: usize) -> String {
    match count {
        1 => "1 song".to_string(),
        count => format!("{count} songs"),
    }
}

/// The keys of the library's songs among `ids` in their order. AudioMuse-AI's ids that
/// the library lacks drop out; none at all is an error, not an empty queue.
fn known<H: Host>(host: &H, ids: &[String]) -> Result<Vec<String>, String> {
    let keys: Vec<String> = in_library(host, ids)?
        .into_iter()
        .map(|track| track.key)
        .collect();
    if keys.is_empty() {
        return Err("Nothing AudioMuse-AI found is in this library.".to_string());
    }

    Ok(keys)
}

/// Queues the library's songs among `ids` and says so, `what` telling the songs apart
/// ("that sound alike").
fn queue<H: Host>(host: &H, ids: &[String], mode: Queue, what: &str) -> Result<String, String> {
    let keys = known(host, ids)?;

    host.queue(&keys, mode)?;
    let count = songs(keys.len());
    Ok(match mode {
        Queue::Replace => format!("Playing {count} {what}."),
        Queue::Append => format!("Added {count} {what} to the queue."),
    })
}

fn describe<H: Host>(
    host: &H,
    muse: &AudioMuse<H>,
    input: Option<String>,
    mode: Queue,
) -> Result<String, String> {
    let query = input.as_deref().map(str::trim).unwrap_or_default();
    if query.is_empty() {
        return Err("Describe the music to look for.".to_string());
    }

    let ids = muse.describe(query, DESCRIBE_LIMIT)?;
    queue(host, &ids, mode, &format!("that sound like \"{query}\""))
}

fn sound<H: Host>(host: &H, muse: &AudioMuse<H>, mode: Queue) -> Result<String, String> {
    let ids = muse.fingerprint(FINGERPRINT_COUNT)?;
    queue(host, &ids, mode, "from your listening profile")
}

/// The library keys of the songs an action was run on.
fn songs_of<H: Host>(host: &H, target: &ActionTarget) -> Result<Vec<String>, String> {
    let tracks = match target {
        ActionTarget::None => Vec::new(),
        ActionTarget::Tracks(keys) => return Ok(keys.clone()),
        ActionTarget::Album(id) => host.album_tracks(id)?,
        ActionTarget::Artist(key) => host.artist_tracks(key)?,
    };

    Ok(tracks.into_iter().map(|track| track.key).collect())
}

fn alikes<H: Host>(
    host: &H,
    muse: &AudioMuse<H>,
    target: &ActionTarget,
    mode: Queue,
) -> Result<String, String> {
    let own = songs_of(host, target)?;
    if own.is_empty() {
        return Err("There are no songs to match.".to_string());
    }

    let ids = sound_alikes(muse, &own, &sample(&own, ACTION_SAMPLES), Wait::Action)?;
    if ids.is_empty() {
        return Err("AudioMuse-AI has not analysed these songs yet.".to_string());
    }

    queue(host, &ids, mode, "that sound alike")
}

/// Songs that lead from the first of two selected songs to the second.
fn path<H: Host>(host: &H, muse: &AudioMuse<H>, target: &ActionTarget) -> Result<String, String> {
    // kopuz offers the action on any selection, as a manifest cannot ask for two songs.
    let ActionTarget::Tracks(ends) = target else {
        return Err(PICK_TWO.to_string());
    };
    let [from, to] = ends.as_slice() else {
        return Err(PICK_TWO.to_string());
    };

    let ids = muse.path(from, to, PATH_STEPS)?;
    let keys = known(host, &ids)?;

    // With shuffle on, kopuz mixes what replaces the queue but keeps the order of what is
    // added, and the order is the whole point of a path.
    let (first, rest) = keys.split_at(1);
    host.queue(first, Queue::Replace)?;
    if !rest.is_empty() {
        host.queue(rest, Queue::Append)?;
    }

    Ok(format!(
        "Playing {} from one to the other.",
        songs(keys.len())
    ))
}

pub fn run<H: Host>(
    host: &H,
    muse: &AudioMuse<H>,
    id: &str,
    target: &ActionTarget,
    input: Option<String>,
) -> Result<Option<String>, String> {
    let notice = match id {
        DESCRIBE => describe(host, muse, input, Queue::Replace)?,
        DESCRIBE_APPEND => describe(host, muse, input, Queue::Append)?,
        SOUND => sound(host, muse, Queue::Replace)?,
        SOUND_APPEND => sound(host, muse, Queue::Append)?,
        ALIKES => alikes(host, muse, target, Queue::Replace)?,
        ALIKES_APPEND => alikes(host, muse, target, Queue::Append)?,
        PATH => path(host, muse, target)?,
        _ => return Err(format!("This plugin has no action {id}.")),
    };

    Ok(Some(notice))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CLAP_SEARCH, FIND_PATH, FINGERPRINT, Fake, SIMILAR_TRACKS, keys};

    #[test]
    fn a_description_replaces_the_queue_with_what_the_library_has_in_the_servers_order() {
        let fake = Fake::new(&["a1", "b2", "c3"]).route("/api/clap/search", 200, CLAP_SEARCH);
        let muse = fake.muse();

        let notice = run(
            &fake,
            &muse,
            DESCRIBE,
            &ActionTarget::None,
            Some(" calm piano ".into()),
        );

        assert_eq!(
            notice,
            Ok(Some(
                "Playing 2 songs that sound like \"calm piano\".".into()
            ))
        );
        assert_eq!(fake.queued(Queue::Replace), [keys(&["b2", "a1"])]);
        let body = fake.sent()[0].body.clone().expect("a body");
        assert!(body.contains(r#""query":"calm piano""#), "{body}");
        assert!(body.contains(r#""limit":50"#), "{body}");
    }

    #[test]
    fn an_empty_description_asks_for_words_and_sends_nothing() {
        let fake = Fake::new(&["a1"]);
        let muse = fake.muse();

        let notice = run(
            &fake,
            &muse,
            DESCRIBE,
            &ActionTarget::None,
            Some("  ".into()),
        );

        assert_eq!(notice, Err("Describe the music to look for.".into()));
        assert!(fake.sent().is_empty());
    }

    #[test]
    fn nothing_in_the_library_is_an_error_and_the_queue_stays() {
        let fake = Fake::new(&["other"]).route("/api/clap/search", 200, CLAP_SEARCH);
        let muse = fake.muse();

        let notice = run(
            &fake,
            &muse,
            DESCRIBE,
            &ActionTarget::None,
            Some("x".into()),
        );

        assert_eq!(
            notice,
            Err("Nothing AudioMuse-AI found is in this library.".into())
        );
        assert!(fake.queued(Queue::Replace).is_empty());
    }

    fn described(status: u16) -> Result<Option<String>, String> {
        let fake = Fake::new(&["a1"]).route("/api/clap/search", status, "{}");
        let muse = fake.muse();

        run(
            &fake,
            &muse,
            DESCRIBE,
            &ActionTarget::None,
            Some("x".into()),
        )
    }

    #[test]
    fn text_search_switched_off_or_not_ready_says_which() {
        // AudioMuse-AI answers 400 when CLAP is off, 503 before the songs are analysed.
        assert_eq!(
            described(400),
            Err("This AudioMuse-AI does not offer search by description.".into())
        );
        assert_eq!(
            described(503),
            Err("AudioMuse-AI has not analysed the library for this yet. Run its song analysis first.".into())
        );
    }

    #[test]
    fn a_text_search_that_takes_too_long_asks_to_try_again() {
        let fake = Fake::new(&["a1"]).slow();
        let muse = fake.muse();

        let notice = run(
            &fake,
            &muse,
            DESCRIBE,
            &ActionTarget::None,
            Some("x".into()),
        );

        assert_eq!(
            notice,
            Err("AudioMuse-AI took too long to search. Try again in a minute.".into())
        );
    }

    #[test]
    fn an_instance_without_text_search_says_so() {
        let fake = Fake::new(&["a1"]).route("/api/clap/search", 404, "");
        let muse = fake.muse();

        let notice = run(
            &fake,
            &muse,
            DESCRIBE,
            &ActionTarget::None,
            Some("x".into()),
        );

        assert_eq!(
            notice,
            Err("This AudioMuse-AI does not offer search by description.".into())
        );
    }

    #[test]
    fn your_sound_queues_the_listening_profile() {
        let fake =
            Fake::new(&["s3", "s9"]).route("/api/sonic_fingerprint/generate", 200, FINGERPRINT);
        let muse = fake.muse();

        let notice = run(&fake, &muse, SOUND, &ActionTarget::None, None);

        assert_eq!(
            notice,
            Ok(Some("Playing 2 songs from your listening profile.".into()))
        );
        assert_eq!(fake.queued(Queue::Replace), [keys(&["s9", "s3"])]);
    }

    #[test]
    fn sound_alikes_of_an_album_leave_out_the_album() {
        let fake = Fake::new(&["a1", "a2", "t1", "t2"])
            .album("album", &["a1", "a2"])
            .route("/api/similar_tracks", 200, SIMILAR_TRACKS);
        let muse = fake.muse();

        let notice = run(
            &fake,
            &muse,
            ALIKES,
            &ActionTarget::Album("album".into()),
            None,
        );

        assert_eq!(notice, Ok(Some("Playing 2 songs that sound alike.".into())));
        assert_eq!(fake.queued(Queue::Replace), [keys(&["t1", "t2"])]);
    }

    #[test]
    fn sound_alikes_of_tracks_and_artists_ask_about_those_songs() {
        let fake = Fake::new(&["a1", "t1", "t2"])
            .artist_songs("ar", &["a1"])
            .route("/api/similar_tracks", 200, SIMILAR_TRACKS);
        let muse = fake.muse();

        run(
            &fake,
            &muse,
            ALIKES,
            &ActionTarget::Tracks(keys(&["a1"])),
            None,
        )
        .expect("tracks");
        run(
            &fake,
            &muse,
            ALIKES,
            &ActionTarget::Artist("ar".into()),
            None,
        )
        .expect("artist");

        let asked: Vec<_> = fake
            .sent()
            .iter()
            .map(|request| request.query[0].1.clone())
            .collect();
        assert_eq!(asked, ["a1", "a1"]);
    }

    #[test]
    fn sound_alikes_of_songs_the_server_has_not_analysed_say_so() {
        let fake = Fake::new(&["a1"]);
        let muse = fake.muse();

        let notice = run(
            &fake,
            &muse,
            ALIKES,
            &ActionTarget::Tracks(keys(&["a1"])),
            None,
        );

        assert_eq!(
            notice,
            Err("AudioMuse-AI has not analysed these songs yet.".into())
        );
    }

    #[test]
    fn the_adding_actions_append_and_leave_the_queue_as_it_is() {
        let runs = [
            (
                DESCRIBE_APPEND,
                "Added 2 songs that sound like \"calm piano\" to the queue.",
                ["b2", "a1"],
            ),
            (
                SOUND_APPEND,
                "Added 2 songs from your listening profile to the queue.",
                ["s9", "s3"],
            ),
            (
                ALIKES_APPEND,
                "Added 2 songs that sound alike to the queue.",
                ["t1", "t2"],
            ),
        ];
        for (id, notice, added) in runs {
            let fake = Fake::new(&["a1", "b2", "s3", "s9", "t1", "t2"])
                .route("/api/clap/search", 200, CLAP_SEARCH)
                .route("/api/sonic_fingerprint/generate", 200, FINGERPRINT)
                .route("/api/similar_tracks", 200, SIMILAR_TRACKS);
            let target = match id {
                ALIKES_APPEND => ActionTarget::Tracks(keys(&["seed"])),
                _ => ActionTarget::None,
            };

            let said = run(&fake, &fake.muse(), id, &target, Some("calm piano".into()));

            assert_eq!(said, Ok(Some(notice.into())));
            assert_eq!(fake.queued(Queue::Append), [keys(&added)], "{id}");
            assert!(fake.queued(Queue::Replace).is_empty(), "{id}");
        }
    }

    #[test]
    fn a_path_plays_from_the_first_selected_song_to_the_second() {
        // The library lacks p2, a step on the way.
        let fake = Fake::new(&["p1", "p3"]).route("/api/find_path", 200, FIND_PATH);
        let ends = ActionTarget::Tracks(keys(&["p1", "p3"]));

        let notice = run(&fake, &fake.muse(), PATH, &ends, None);

        assert_eq!(
            notice,
            Ok(Some("Playing 2 songs from one to the other.".into()))
        );
        // One replacing call of both would let kopuz's shuffle mix the way.
        assert_eq!(fake.queued(Queue::Replace), [keys(&["p1"])]);
        assert_eq!(fake.queued(Queue::Append), [keys(&["p3"])]);
    }

    #[test]
    fn a_path_needs_exactly_two_songs_and_asks_for_them() {
        let fake = Fake::new(&["a", "b", "c"]);

        for ends in [&["a"][..], &["a", "b", "c"]] {
            let ends = ActionTarget::Tracks(keys(ends));
            let notice = run(&fake, &fake.muse(), PATH, &ends, None);
            assert_eq!(notice, Err(PICK_TWO.into()));
        }

        assert!(fake.sent().is_empty());
    }

    #[test]
    fn an_unknown_action_is_an_error() {
        let fake = Fake::new(&[]);
        let muse = fake.muse();

        assert!(run(&fake, &muse, "nope", &ActionTarget::None, None).is_err());
    }
}
