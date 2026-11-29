//! AudioMuse-AI: what sounds like what, from a sonic analysis server beside
//! the library.
//!
//! ```text
//! kopuz ──▶ lib.rs ──▶ radio.rs    songs like the one that ended
//!                  ├─▶ actions.rs  describe, your sound, sound-alikes
//!                  └─▶ panel.rs    "Sounds like" on albums and artists
//!                          │
//!                    picks.rs, sound.rs   ids to library songs, a profile in words
//!                          │
//!                    audiomuse.rs   the server's HTTP and JSON
//!                          │
//!                      host.rs      network, library, queue of kopuz
//! ```
//! Its song ids are the library's own track keys, so every answer is
//! checked against the library before anything is queued.

mod actions;
mod audiomuse;
mod host;
#[cfg(test)]
mod limits;
mod panel;
mod picks;
mod radio;
mod sound;
#[cfg(test)]
mod testing;

use kopuz_plugin_sdk::SourceError;
use kopuz_plugin_sdk::integration::{
    ActionTarget, Block, Integration, PanelTarget, Settings, Song,
};

use audiomuse::{AudioMuse, Error};
use host::Wasm;

const URL: &str = "url";
const TOKEN: &str = "token";

pub struct Plugin {
    url: String,
    token: String,
}

impl Plugin {
    fn muse(&self) -> Result<AudioMuse<'static, Wasm>, Error> {
        AudioMuse::new(&Wasm, &self.url, &self.token)
    }
}

impl Integration for Plugin {
    fn open(settings: Settings) -> Self {
        Plugin {
            url: settings.get(URL).unwrap_or_default().to_string(),
            token: settings.get(TOKEN).unwrap_or_default().to_string(),
        }
    }

    fn validate(&self) -> Result<(), SourceError> {
        let checked = self.muse().and_then(|muse| muse.check());
        match checked {
            Ok(()) => Ok(()),
            Err(error @ (Error::BadUrl | Error::Rejected)) => {
                Err(SourceError::InvalidInput(error.to_string()))
            }
            Err(error) => Err(SourceError::Backend(error.to_string())),
        }
    }

    fn run_action(
        &self,
        id: &str,
        target: ActionTarget,
        input: Option<String>,
    ) -> Result<Option<String>, String> {
        actions::run(&Wasm, &self.muse()?, id, &target, input)
    }

    fn render_panel(&self, id: &str, target: PanelTarget) -> Result<Vec<Block>, String> {
        panel::render(&Wasm, &self.muse()?, id, target)
    }

    fn radio(&self, seed: Song, recent: Vec<String>) -> Result<Vec<String>, String> {
        radio::radio(&Wasm, &self.muse()?, &seed.key, &recent)
    }
}

kopuz_plugin_sdk::export_integration!(Plugin);
