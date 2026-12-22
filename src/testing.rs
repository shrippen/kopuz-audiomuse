//! A host that answers from tables, for the tests.

use std::cell::RefCell;
use std::collections::HashMap;

use crate::audiomuse::AudioMuse;
use crate::host::{Failure, Host, Queue, Reply, Request, Track};

const BASE: &str = "http://muse.test";
pub const TOKEN: &str = "secret-token";

// Answers of a real AudioMuse-AI server.
pub const CLAP_SEARCH: &str = include_str!("../tests/fixtures/clap-search.json");
pub const FINGERPRINT: &str = include_str!("../tests/fixtures/sonic-fingerprint.json");
pub const SIMILAR_TRACKS: &str = include_str!("../tests/fixtures/similar-tracks.json");
pub const SCORE: &str = include_str!("../tests/fixtures/score.json");
pub const SCORE_MOODS: &str = include_str!("../tests/fixtures/score-moods.json");
pub const SCORE_SPARSE: &str = include_str!("../tests/fixtures/score-sparse.json");
pub const HEALTH: &str = include_str!("../tests/fixtures/health.json");
// Not a real answer: written from what `app_path.py` of AudioMuse-AI 3.8.4 returns.
pub const FIND_PATH: &str = include_str!("../tests/fixtures/find-path.json");

pub fn keys(keys: &[&str]) -> Vec<String> {
    keys.iter().map(|key| key.to_string()).collect()
}

pub struct Fake {
    library: Vec<Track>,
    /// Path to status and body; a path not listed is a 404.
    routes: HashMap<String, (u16, String)>,
    albums: HashMap<String, Vec<String>>,
    artists: HashMap<String, Vec<String>>,
    down: bool,
    slow: bool,
    /// Which requests time out, counted from 1.
    late: Vec<usize>,
    sent: RefCell<Vec<Request>>,
    queued: RefCell<Vec<(Queue, Vec<String>)>>,
}

impl Fake {
    pub fn new(library: &[&str]) -> Self {
        Self {
            library: library
                .iter()
                .map(|key| Track {
                    key: key.to_string(),
                    artist: String::new(),
                })
                .collect(),
            routes: HashMap::new(),
            albums: HashMap::new(),
            artists: HashMap::new(),
            down: false,
            slow: false,
            late: Vec::new(),
            sent: RefCell::default(),
            queued: RefCell::default(),
        }
    }

    pub fn track_artist(mut self, key: &str, artist: &str) -> Self {
        for track in self.library.iter_mut().filter(|track| track.key == key) {
            track.artist = artist.to_string();
        }
        self
    }

    pub fn route(mut self, path: &str, status: u16, body: &str) -> Self {
        self.routes
            .insert(path.to_string(), (status, body.to_string()));
        self
    }

    pub fn album(mut self, id: &str, tracks: &[&str]) -> Self {
        self.albums.insert(id.to_string(), keys(tracks));
        self
    }

    pub fn artist_songs(mut self, artist: &str, tracks: &[&str]) -> Self {
        self.artists.insert(artist.to_string(), keys(tracks));
        self
    }

    /// No request gets an answer.
    pub fn down(mut self) -> Self {
        self.down = true;
        self
    }

    /// Every request waits past its timeout.
    pub fn slow(mut self) -> Self {
        self.slow = true;
        self
    }

    pub fn muse(&self) -> AudioMuse<'_, Self> {
        AudioMuse::new(self, BASE, TOKEN).expect("a valid address")
    }

    /// The requests with these numbers time out, counted from 1.
    pub fn late(mut self, requests: &[usize]) -> Self {
        self.late = requests.to_vec();
        self
    }

    pub fn sent(&self) -> Vec<Request> {
        self.sent.borrow().clone()
    }

    /// What was queued in this mode, a list of keys per call.
    pub fn queued(&self, mode: Queue) -> Vec<Vec<String>> {
        self.queued
            .borrow()
            .iter()
            .filter(|(how, _)| *how == mode)
            .map(|(_, keys)| keys.clone())
            .collect()
    }
}

impl Host for Fake {
    fn send(&self, request: &Request) -> Result<Reply, Failure> {
        self.sent.borrow_mut().push(request.clone());
        if self.down {
            return Err(Failure::Unreachable);
        }
        if self.slow || self.late.contains(&self.sent.borrow().len()) {
            return Err(Failure::TimedOut);
        }

        let path = request.url.strip_prefix(BASE).unwrap_or_default();
        let (status, body) = self
            .routes
            .get(path)
            .cloned()
            .unwrap_or((404, "<html></html>".to_string()));
        Ok(Reply {
            status,
            body: body.into_bytes(),
        })
    }

    fn tracks(&self, keys: &[String]) -> Result<Vec<Track>, String> {
        Ok(keys
            .iter()
            .filter_map(|key| self.library.iter().find(|track| track.key == *key))
            .cloned()
            .collect())
    }

    fn album_tracks(&self, album_id: &str) -> Result<Vec<Track>, String> {
        self.tracks(self.albums.get(album_id).map_or(&[][..], Vec::as_slice))
    }

    fn artist_tracks(&self, artist_key: &str) -> Result<Vec<Track>, String> {
        self.tracks(self.artists.get(artist_key).map_or(&[][..], Vec::as_slice))
    }

    fn queue(&self, keys: &[String], mode: Queue) -> Result<(), String> {
        self.queued.borrow_mut().push((mode, keys.to_vec()));
        Ok(())
    }
}
