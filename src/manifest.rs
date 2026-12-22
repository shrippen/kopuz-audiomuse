//! Tests only: the names in `kopuz-plugin.toml` are the names the code answers to.
//! A name changed on one side only shows up as a failure here, not in a running kopuz.

use crate::actions::{ALIKES, ALIKES_APPEND, DESCRIBE, DESCRIBE_APPEND, PATH, SOUND, SOUND_APPEND};
use crate::panel::SOUNDS_LIKE;
use crate::{TOKEN, URL};

const MANIFEST: &str = include_str!("../kopuz-plugin.toml");

pub(crate) const ACTION_TABLE: &str = "[[integration.action]]";
const PANEL_TABLE: &str = "[[integration.panel]]";
const FIELD_TABLE: &str = "[[integration.field]]";

/// The `key` values of every `[[table]]` entry of the manifest, in file order.
pub(crate) fn values(table: &str, key: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut inside = false;

    for line in MANIFEST.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == table;
            continue;
        }

        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        if inside && name.trim() == key {
            found.push(value.trim().trim_matches('"').to_string());
        }
    }

    found
}

/// The value of `key` above the manifest's first `[table]`.
fn top_level(key: &str) -> Option<&'static str> {
    MANIFEST
        .lines()
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split_once('='))
        .find(|(name, _)| name.trim() == key)
        .map(|(_, value)| value.trim().trim_matches('"'))
}

#[test]
fn the_manifests_actions_are_the_ones_the_code_runs() {
    assert_eq!(
        values(ACTION_TABLE, "id"),
        [
            DESCRIBE,
            DESCRIBE_APPEND,
            SOUND,
            SOUND_APPEND,
            ALIKES,
            ALIKES_APPEND,
            PATH
        ]
    );
}

#[test]
fn the_manifests_panel_is_the_one_the_code_draws() {
    assert_eq!(values(PANEL_TABLE, "id"), [SOUNDS_LIKE]);
}

#[test]
fn the_manifests_fields_are_the_settings_the_code_reads() {
    assert_eq!(values(FIELD_TABLE, "key"), [URL, TOKEN]);
}

// kopuz reads the manifest's version, Rust the one of `Cargo.toml`; a release raises both.
#[test]
fn the_manifest_and_the_crate_name_the_same_version() {
    assert_eq!(top_level("version"), Some(env!("CARGO_PKG_VERSION")));
}
