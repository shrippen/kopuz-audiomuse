//! The manifest's actions: music by description, your sound, sound-alikes.

use std::collections::HashSet;

use kopuz_plugin_sdk::integration::ActionTarget;

use crate::audiomuse::{AudioMuse, Wait};
use crate::host::Host;
use crate::picks::{in_library, neighbours, rank, sample};

pub const DESCRIBE: &str = "describe";
pub const SOUND: &str = "sound";
pub const ALIKES: &str = "alikes";

/// Songs a text search asks for.
const DESCRIBE_LIMIT: usize = 50;
/// Songs a listening-profile pick asks for.
const FINGERPRINT_COUNT: usize = 50;
/// Sound-alikes queued.
const ALIKES_COUNT: usize = 50;

fn songs(count: usize) -> String {
    match count {
        1 => "1 song".to_string(),
        count => format!("{count} songs"),
    }
}

/// Queues the library's songs among `ids` in their order and returns how many.
/// AudioMuse-AI's ids that the library lacks drop out; none at all is an error, not an empty queue.
fn play<H: Host>(host: &H, ids: &[String]) -> Result<usize, String> {
    let keys: Vec<String> = in_library(host, ids)?
        .into_iter()
        .map(|track| track.key)
        .collect();
    if keys.is_empty() {
        return Err("Nothing AudioMuse-AI found is in this library.".to_string());
    }

    host.play(&keys)?;
    Ok(keys.len())
}

fn describe<H: Host>(
    host: &H,
    muse: &AudioMuse<H>,
    input: Option<String>,
) -> Result<String, String> {
    let query = input.as_deref().map(str::trim).unwrap_or_default();
    if query.is_empty() {
        return Err("Describe the music to look for.".to_string());
    }

    let ids = muse.describe(query, DESCRIBE_LIMIT)?;
    let count = play(host, &ids)?;
    Ok(format!(
        "Playing {} that sound like \"{query}\".",
        songs(count)
    ))
}

fn sound<H: Host>(host: &H, muse: &AudioMuse<H>) -> Result<String, String> {
    let ids = muse.fingerprint(FINGERPRINT_COUNT)?;
    let count = play(host, &ids)?;
    Ok(format!(
        "Playing {} from your listening profile.",
        songs(count)
    ))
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

fn alikes<H: Host>(host: &H, muse: &AudioMuse<H>, target: &ActionTarget) -> Result<String, String> {
    let own = songs_of(host, target)?;
    if own.is_empty() {
        return Err("There are no songs to match.".to_string());
    }

    let hits = neighbours(muse, &sample(&own, Wait::Action), Wait::Action)?;
    let leave_out: HashSet<&str> = own.iter().map(String::as_str).collect();
    let mut ids = rank(&hits, &leave_out);
    ids.truncate(ALIKES_COUNT);
    if ids.is_empty() {
        return Err("AudioMuse-AI has not analysed these songs yet.".to_string());
    }

    let count = play(host, &ids)?;
    Ok(format!("Playing {} that sound alike.", songs(count)))
}

pub fn run<H: Host>(
    host: &H,
    muse: &AudioMuse<H>,
    id: &str,
    target: &ActionTarget,
    input: Option<String>,
) -> Result<Option<String>, String> {
    let notice = match id {
        DESCRIBE => describe(host, muse, input)?,
        SOUND => sound(host, muse)?,
        ALIKES => alikes(host, muse, target)?,
        _ => return Err(format!("This plugin has no action {id}.")),
    };

    Ok(Some(notice))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Fake, keys};

    const SEARCH: &str = include_str!("../tests/fixtures/clap-search.json");
    const PROFILE: &str = include_str!("../tests/fixtures/sonic-fingerprint.json");
    const SIMILAR: &str = include_str!("../tests/fixtures/similar-tracks.json");

    #[test]
    fn a_description_replaces_the_queue_with_what_the_library_has_in_the_servers_order() {
        let fake = Fake::new(&["a1", "b2", "c3"]).route("/api/clap/search", 200, SEARCH);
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
        assert_eq!(fake.played(), [keys(&["b2", "a1"])]);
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
        let fake = Fake::new(&["other"]).route("/api/clap/search", 200, SEARCH);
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
        assert!(fake.played().is_empty());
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
            Err("AudioMuse-AI is still starting its search. Try again in a minute.".into())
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
        let fake = Fake::new(&["s3", "s9"]).route("/api/sonic_fingerprint/generate", 200, PROFILE);
        let muse = fake.muse();

        let notice = run(&fake, &muse, SOUND, &ActionTarget::None, None);

        assert_eq!(
            notice,
            Ok(Some("Playing 2 songs from your listening profile.".into()))
        );
        assert_eq!(fake.played(), [keys(&["s9", "s3"])]);
    }

    #[test]
    fn sound_alikes_of_an_album_leave_out_the_album() {
        let fake = Fake::new(&["a1", "a2", "t1", "t2"])
            .album("album", &["a1", "a2"])
            .route("/api/similar_tracks", 200, SIMILAR);
        let muse = fake.muse();

        let notice = run(
            &fake,
            &muse,
            ALIKES,
            &ActionTarget::Album("album".into()),
            None,
        );

        assert_eq!(notice, Ok(Some("Playing 2 songs that sound alike.".into())));
        assert_eq!(fake.played(), [keys(&["t1", "t2"])]);
    }

    #[test]
    fn sound_alikes_of_tracks_and_artists_ask_about_those_songs() {
        let fake = Fake::new(&["a1", "t1", "t2"])
            .artist_of("ar", &["a1"])
            .route("/api/similar_tracks", 200, SIMILAR);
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
    fn an_unknown_action_is_an_error() {
        let fake = Fake::new(&[]);
        let muse = fake.muse();

        assert!(run(&fake, &muse, "nope", &ActionTarget::None, None).is_err());
    }
}
