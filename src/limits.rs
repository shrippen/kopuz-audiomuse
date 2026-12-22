//! kopuz gives every call a time limit (`daemon/plugin-host/src/integration.rs`
//! on master) and drops the instance of a plugin that waits past it. A plugin's
//! calls run one after another, so a panel being drawn also holds the radio.

use std::time::Duration;

use kopuz_plugin_sdk::integration::{ActionTarget, PanelTarget};

use crate::manifest::{ACTION_TABLE, values};
use crate::testing::{CLAP_SEARCH, FIND_PATH, FINGERPRINT, Fake, SCORE, keys};
use crate::{actions, panel, radio};

/// `CALL_LIMIT`: the host's request timeout (30 s) and 10 s more.
const CALL_LIMIT: Duration = Duration::from_secs(40);
const RADIO_LIMIT: Duration = Duration::from_secs(10);

/// A neighbour outside the album, so every action has something to queue.
const SIMILAR: &str = r#"[{"item_id":"x1","distance":0.1}]"#;
const ALBUM: [&str; 8] = ["t1", "t2", "t3", "t4", "t5", "t6", "t7", "t8"];

/// The longest the requests sent so far could have waited, one after another.
fn waited(fake: &Fake) -> Duration {
    fake.sent().iter().map(|request| request.timeout).sum()
}

fn server() -> Fake {
    let mut library: Vec<&str> = ALBUM.to_vec();
    library.extend(["a1", "b2", "c3", "s3", "s9", "x1", "p1"]);
    Fake::new(&library)
        .album("al", &ALBUM)
        .route("/api/similar_tracks", 200, SIMILAR)
        .route("/external/get_score", 200, SCORE)
        .route("/api/clap/search", 200, CLAP_SEARCH)
        .route("/api/find_path", 200, FIND_PATH)
        .route("/api/sonic_fingerprint/generate", 200, FINGERPRINT)
}

#[test]
fn the_radio_answers_within_its_limit() {
    let fake = server();
    let muse = fake.muse();

    radio::radio(&fake, &muse, "t1", &[]).expect("radio");

    assert!(waited(&fake) < RADIO_LIMIT, "{:?}", waited(&fake));
}

#[test]
fn a_panel_leaves_the_radio_its_time() {
    let fake = server();
    let muse = fake.muse();

    panel::render(
        &fake,
        &muse,
        panel::SOUNDS_LIKE,
        PanelTarget::Album("al".into()),
    )
    .expect("panel");

    assert!(waited(&fake) < RADIO_LIMIT, "{:?}", waited(&fake));
}

#[test]
fn every_action_answers_within_the_call_limit() {
    let runs = [
        (
            actions::DESCRIBE,
            ActionTarget::None,
            Some("calm piano".to_string()),
        ),
        (
            actions::DESCRIBE_APPEND,
            ActionTarget::None,
            Some("calm piano".to_string()),
        ),
        (actions::SOUND, ActionTarget::None, None),
        (actions::SOUND_APPEND, ActionTarget::None, None),
        (actions::ALIKES, ActionTarget::Album("al".into()), None),
        (actions::ALIKES, ActionTarget::Tracks(keys(&ALBUM)), None),
        (
            actions::ALIKES_APPEND,
            ActionTarget::Album("al".into()),
            None,
        ),
        (
            actions::PATH,
            ActionTarget::Tracks(keys(&["t1", "t2"])),
            None,
        ),
    ];

    // An action the manifest gains must be timed here too.
    for id in values(ACTION_TABLE, "id") {
        assert!(runs.iter().any(|(run, ..)| *run == id), "{id} is not timed");
    }

    for (id, target, input) in runs {
        let fake = server();
        let muse = fake.muse();

        actions::run(&fake, &muse, id, &target, input).expect(id);

        assert!(waited(&fake) < CALL_LIMIT, "{id}: {:?}", waited(&fake));
    }
}

#[test]
fn the_setup_check_answers_within_the_call_limit() {
    let fake = server().route("/api/health", 200, "{}");

    fake.muse().check().expect("check");

    assert!(waited(&fake) < CALL_LIMIT, "{:?}", waited(&fake));
}
