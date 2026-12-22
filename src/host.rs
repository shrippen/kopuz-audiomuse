//! What the plugin needs from kopuz (the network, the library, the queue),
//! behind a trait so the logic runs natively against a fake.

use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub method: Method,
    pub url: String,
    pub query: Vec<(String, String)>,
    /// A JSON document.
    pub body: Option<String>,
    /// Sent as a bearer token; empty sends none.
    pub bearer: String,
    pub timeout: Duration,
}

pub struct Reply {
    pub status: u16,
    pub body: Vec<u8>,
}

/// Why no answer came. Neither says where the request went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    Unreachable,
    /// The server took longer than the request may wait.
    TimedOut,
    Refused,
}

/// A library track, as much of it as the plugin uses.
#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub key: String,
    pub artist: String,
}

/// What becomes of the queue when songs are found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Queue {
    /// The songs become the queue and the first one plays.
    Replace,
    /// The songs go to the end of the queue; what plays goes on.
    Append,
}

pub trait Host {
    fn send(&self, request: &Request) -> Result<Reply, Failure>;

    /// The tracks with these keys, in that order; a key the library lacks is left out.
    fn tracks(&self, keys: &[String]) -> Result<Vec<Track>, String>;
    fn album_tracks(&self, album_id: &str) -> Result<Vec<Track>, String>;
    fn artist_tracks(&self, artist_key: &str) -> Result<Vec<Track>, String>;

    fn queue(&self, keys: &[String], mode: Queue) -> Result<(), String>;
}

/// The host the plugin runs under.
pub struct Wasm;

fn tracks(found: Vec<kopuz_plugin_sdk::integration::library::Track>) -> Vec<Track> {
    found
        .into_iter()
        .map(|track| Track {
            key: track.key,
            artist: track.artist,
        })
        .collect()
}

impl Host for Wasm {
    fn send(&self, request: &Request) -> Result<Reply, Failure> {
        use kopuz_plugin_sdk::http::{Client, Error};

        let method = match request.method {
            Method::Get => "GET",
            Method::Post => "POST",
        };
        let mut call = Client::new()
            .request(method, &request.url)
            .query(&request.query)
            .timeout(request.timeout);
        if !request.bearer.is_empty() {
            call = call.bearer_auth(&request.bearer);
        }
        if let Some(body) = &request.body {
            call = call
                .body(body.as_bytes())
                .header("Content-Type", "application/json");
        }

        match call.send() {
            Ok(response) => Ok(Reply {
                status: response.status(),
                body: response.into_bytes(),
            }),
            Err(Error::Denied(_) | Error::Request(_)) => Err(Failure::Refused),
            Err(Error::Timeout) => Err(Failure::TimedOut),
            Err(_) => Err(Failure::Unreachable),
        }
    }

    fn tracks(&self, keys: &[String]) -> Result<Vec<Track>, String> {
        kopuz_plugin_sdk::integration::library::tracks(keys).map(tracks)
    }

    fn album_tracks(&self, album_id: &str) -> Result<Vec<Track>, String> {
        kopuz_plugin_sdk::integration::library::album_tracks(album_id).map(tracks)
    }

    fn artist_tracks(&self, artist_key: &str) -> Result<Vec<Track>, String> {
        kopuz_plugin_sdk::integration::library::artist_tracks(artist_key).map(tracks)
    }

    fn queue(&self, keys: &[String], mode: Queue) -> Result<(), String> {
        use kopuz_plugin_sdk::integration::playback::{QueueMode, queue};

        let mode = match mode {
            Queue::Replace => QueueMode::Replace,
            Queue::Append => QueueMode::Append,
        };
        queue(keys, mode)
    }
}
