//! The AudioMuse-AI server, the sonic analysis server beside a Navidrome
//! library: paths, timeouts, JSON and what its statuses mean. Its song ids
//! are the library's own track keys.

use std::fmt;
use std::time::Duration;

use serde::Deserialize;

use crate::host::{Failure, Host, Method, Request};

const QUICK_TIMEOUT: Duration = Duration::from_secs(15);
const FINGERPRINT_TIMEOUT: Duration = Duration::from_secs(45);
/// The first text search loads the model, which takes tens of seconds.
const DESCRIBE_TIMEOUT: Duration = Duration::from_secs(90);
const UNAUTHORIZED: u16 = 401;
const FORBIDDEN: u16 = 403;
const NOT_FOUND: u16 = 404;
const UNAVAILABLE: u16 = 503;
/// A song id no library holds, to see whether the token is accepted.
const TOKEN_PROBE_ID: &str = "kopuz-token-check";

/// Messages never carry the address or the token.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    BadUrl,
    Unreachable,
    Refused,
    Rejected,
    Status(u16),
    Malformed,
    /// 404: the instance is older than the call; 503: the call is switched off.
    NotOffered(&'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::BadUrl => {
                f.write_str("The AudioMuse-AI address must start with http:// or https://.")
            }
            Error::Unreachable => f.write_str(
                "AudioMuse-AI did not answer. Check the address and that the server is running.",
            ),
            Error::Refused => f.write_str("kopuz did not allow the request to AudioMuse-AI."),
            Error::Rejected => f.write_str("AudioMuse-AI did not accept the API token."),
            Error::Status(status) => {
                write!(f, "AudioMuse-AI answered with an error (HTTP {status}).")
            }
            Error::Malformed => f.write_str("AudioMuse-AI sent an answer this plugin cannot read."),
            Error::NotOffered(call) => write!(f, "This AudioMuse-AI does not offer {call}."),
        }
    }
}

impl From<Error> for String {
    fn from(error: Error) -> Self {
        error.to_string()
    }
}

/// What AudioMuse-AI heard in one song: genre and style tags and the six moods,
/// each strongest first as it sent them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Score {
    pub tags: Vec<(String, f32)>,
    pub moods: Vec<(String, f32)>,
}

#[derive(Deserialize)]
struct Hit {
    item_id: String,
}

#[derive(Deserialize)]
struct Described {
    results: Vec<Hit>,
}

#[derive(Deserialize)]
struct SimilarTrack {
    item_id: String,
    distance: f32,
}

#[derive(Deserialize)]
struct RawScore {
    mood_vector: Option<String>,
    other_features: Option<String>,
}

/// `"metal:0.647,heavy metal:0.542"` as label and value pairs; a piece that is not one is skipped.
fn labelled(text: &str) -> Vec<(String, f32)> {
    text.split(',')
        .filter_map(|piece| {
            let (label, value) = piece.rsplit_once(':')?;
            let label = label.trim();
            if label.is_empty() {
                return None;
            }
            Some((label.to_string(), value.trim().parse().ok()?))
        })
        .collect()
}

fn read<'a, T: Deserialize<'a>>(body: &'a [u8]) -> Result<T, Error> {
    serde_json::from_slice(body).map_err(|_| Error::Malformed)
}

pub struct AudioMuse<'a, H: Host> {
    host: &'a H,
    base: String,
    token: String,
}

impl<'a, H: Host> AudioMuse<'a, H> {
    pub fn new(host: &'a H, url: &str, token: &str) -> Result<Self, Error> {
        let url = url.trim();
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return Err(Error::BadUrl);
        }

        Ok(Self {
            host,
            base: url.trim_end_matches('/').to_string(),
            token: token.trim().to_string(),
        })
    }

    /// Sends the request and returns the body of a successful answer.
    fn send(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<String>,
        timeout: Duration,
    ) -> Result<Vec<u8>, Error> {
        let request = Request {
            method,
            url: format!("{}{path}", self.base),
            query: query
                .iter()
                .map(|(key, value)| (key.to_string(), value.clone()))
                .collect(),
            body,
            bearer: self.token.clone(),
            timeout,
        };
        let reply = self.host.send(&request).map_err(|failure| match failure {
            Failure::Unreachable => Error::Unreachable,
            Failure::Refused => Error::Refused,
        })?;

        match reply.status {
            UNAUTHORIZED | FORBIDDEN => Err(Error::Rejected),
            status if !(200..300).contains(&status) => Err(Error::Status(status)),
            _ => Ok(reply.body),
        }
    }

    fn get(
        &self,
        path: &str,
        query: &[(&str, String)],
        timeout: Duration,
    ) -> Result<Vec<u8>, Error> {
        self.send(Method::Get, path, query, None, timeout)
    }

    /// Whether the server answers and takes the token.
    pub fn check(&self) -> Result<(), Error> {
        self.get("/api/health", &[], QUICK_TIMEOUT)?;

        // The health check may not ask for the token; a song lookup does.
        match self.score(TOKEN_PROBE_ID) {
            Err(Error::Rejected) => Err(Error::Rejected),
            _ => Ok(()),
        }
    }

    /// Song ids whose sound matches a free-text description.
    pub fn describe(&self, query: &str, limit: usize) -> Result<Vec<String>, Error> {
        let body = serde_json::json!({ "query": query, "limit": limit }).to_string();
        let answer = self.send(
            Method::Post,
            "/api/clap/search",
            &[],
            Some(body),
            DESCRIBE_TIMEOUT,
        );
        let body = match answer {
            Err(Error::Status(NOT_FOUND | UNAVAILABLE)) => {
                return Err(Error::NotOffered("search by description"));
            }
            answer => answer?,
        };

        let found: Described = read(&body)?;
        Ok(found.results.into_iter().map(|hit| hit.item_id).collect())
    }

    /// Song ids that fit the listening profile AudioMuse-AI holds for its configured user.
    pub fn fingerprint(&self, count: usize) -> Result<Vec<String>, Error> {
        let body = self.get(
            "/api/sonic_fingerprint/generate",
            &[("n", count.to_string())],
            FINGERPRINT_TIMEOUT,
        )?;

        let found: Vec<Hit> = read(&body)?;
        Ok(found.into_iter().map(|hit| hit.item_id).collect())
    }

    /// The `count` songs closest in sound to one song with their distance (smaller is
    /// closer); none for a song it has not analysed.
    pub fn similar_tracks(&self, id: &str, count: usize) -> Result<Vec<(String, f32)>, Error> {
        let query = [("item_id", id.to_string()), ("n", count.to_string())];
        let body = match self.get("/api/similar_tracks", &query, QUICK_TIMEOUT) {
            Err(Error::Status(NOT_FOUND)) => return Ok(Vec::new()),
            answer => answer?,
        };

        let found: Vec<SimilarTrack> = read(&body)?;
        Ok(found
            .into_iter()
            .map(|hit| (hit.item_id, hit.distance))
            .collect())
    }

    /// `None` for a song it has not analysed.
    pub fn score(&self, id: &str) -> Result<Option<Score>, Error> {
        let body = match self.get(
            "/external/get_score",
            &[("id", id.to_string())],
            QUICK_TIMEOUT,
        ) {
            Err(Error::Status(NOT_FOUND)) => return Ok(None),
            answer => answer?,
        };

        let raw: RawScore = read(&body)?;
        Ok(Some(Score {
            tags: labelled(raw.mood_vector.as_deref().unwrap_or_default()),
            moods: labelled(raw.other_features.as_deref().unwrap_or_default()),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Fake, TOKEN};

    #[test]
    fn a_text_search_answer_gives_its_ids_in_order() {
        let fake = Fake::new(&[]).route(
            "/api/clap/search",
            200,
            include_str!("../tests/fixtures/clap-search.json"),
        );

        assert_eq!(
            fake.muse().describe("calm piano", 7),
            Ok(vec!["b2".into(), "a1".into()])
        );

        let request = &fake.sent()[0];
        assert_eq!(request.method, Method::Post);
        assert_eq!(request.url, "http://muse.test/api/clap/search");
        assert_eq!(
            request.body.as_deref(),
            Some(r#"{"limit":7,"query":"calm piano"}"#)
        );
        assert_eq!(request.timeout, DESCRIBE_TIMEOUT);
    }

    #[test]
    fn a_fingerprint_answer_gives_its_ids_in_order() {
        let fake = Fake::new(&[]).route(
            "/api/sonic_fingerprint/generate",
            200,
            include_str!("../tests/fixtures/sonic-fingerprint.json"),
        );

        assert_eq!(
            fake.muse().fingerprint(50),
            Ok(vec!["s9".into(), "s3".into()])
        );
        assert_eq!(fake.sent()[0].query, [("n".into(), "50".into())]);
    }

    #[test]
    fn similar_tracks_come_with_their_distance_and_none_for_an_unanalysed_song() {
        let fake = Fake::new(&[]).route(
            "/api/similar_tracks",
            200,
            include_str!("../tests/fixtures/similar-tracks.json"),
        );
        assert_eq!(
            fake.muse().similar_tracks("a b", 20),
            Ok(vec![("t1".into(), 0.12), ("t2".into(), 0.3)])
        );

        let none = Fake::new(&[]);
        assert_eq!(none.muse().similar_tracks("a", 5), Ok(Vec::new()));
    }

    #[test]
    fn a_score_splits_into_tags_and_moods_and_tolerates_nulls() {
        let fake = Fake::new(&[]).route(
            "/external/get_score",
            200,
            include_str!("../tests/fixtures/score.json"),
        );
        let score = fake.muse().score("a").expect("score").expect("analysed");
        assert_eq!(
            score.tags,
            [("metal".to_string(), 0.6), ("rock".to_string(), 0.4)]
        );
        assert_eq!(
            score.moods,
            [("danceable".to_string(), 0.59), ("sad".to_string(), 0.56)]
        );

        let bare = Fake::new(&[]).route(
            "/external/get_score",
            200,
            include_str!("../tests/fixtures/score-sparse.json"),
        );
        assert_eq!(bare.muse().score("a"), Ok(Some(Score::default())));

        assert_eq!(Fake::new(&[]).muse().score("a"), Ok(None));
    }

    #[test]
    fn labelled_values_keep_their_order_and_skip_what_is_not_one() {
        assert_eq!(
            labelled("metal:0.647, heavy metal:0.542,broken,:0.3,x:nan?"),
            [
                ("metal".to_string(), 0.647),
                ("heavy metal".to_string(), 0.542)
            ]
        );
        assert!(labelled("").is_empty());
    }

    #[test]
    fn every_call_sends_the_token_and_none_when_there_is_none() {
        let fake = Fake::new(&[]);
        let _ = fake.muse().fingerprint(1);
        assert_eq!(fake.sent()[0].bearer, TOKEN);

        let open = AudioMuse::new(&fake, "http://muse.test", "  ").expect("client");
        let _ = open.fingerprint(1);
        assert_eq!(fake.sent()[1].bearer, "");
    }

    #[test]
    fn only_an_http_address_is_taken_and_a_trailing_slash_is_dropped() {
        let fake = Fake::new(&[]);
        for url in ["ftp://muse.test", "nonsense", ""] {
            assert!(
                matches!(AudioMuse::new(&fake, url, ""), Err(Error::BadUrl)),
                "{url}"
            );
        }

        let muse = AudioMuse::new(&fake, " https://muse.test:8000/ ", "").expect("client");
        let _ = muse.fingerprint(1);
        assert_eq!(
            fake.sent()[0].url,
            "https://muse.test:8000/api/sonic_fingerprint/generate"
        );
    }

    #[test]
    fn statuses_and_answers_map_to_errors() {
        let ask = |status: u16, body: &str| {
            let fake = Fake::new(&[]).route("/api/sonic_fingerprint/generate", status, body);
            fake.muse().fingerprint(1)
        };

        assert_eq!(ask(401, ""), Err(Error::Rejected));
        assert_eq!(ask(403, ""), Err(Error::Rejected));
        assert_eq!(ask(500, ""), Err(Error::Status(500)));
        assert_eq!(ask(200, "<html></html>"), Err(Error::Malformed));
        assert_eq!(ask(200, r#"{"results":[]}"#), Err(Error::Malformed));
    }

    #[test]
    fn the_check_needs_health_and_a_token_the_server_takes() {
        let healthy = Fake::new(&[]).route(
            "/api/health",
            200,
            include_str!("../tests/fixtures/health.json"),
        );
        assert_eq!(healthy.muse().check(), Ok(()));

        let wrong_token =
            Fake::new(&[])
                .route("/api/health", 200, "{}")
                .route("/external/get_score", 401, "");
        assert_eq!(wrong_token.muse().check(), Err(Error::Rejected));

        assert_eq!(Fake::new(&[]).muse().check(), Err(Error::Status(404)));
        assert_eq!(
            Fake::new(&[]).down().muse().check(),
            Err(Error::Unreachable)
        );
    }

    #[test]
    fn no_message_carries_the_address_or_the_token() {
        let errors = [
            Error::BadUrl,
            Error::Unreachable,
            Error::Refused,
            Error::Rejected,
            Error::Status(500),
            Error::Malformed,
            Error::NotOffered("search by description"),
        ];
        for error in errors {
            let message = error.to_string();
            assert!(message.ends_with('.'), "{message}");
            assert!(
                !message.contains("muse.test") && !message.contains(TOKEN),
                "{message}"
            );
        }
    }
}
