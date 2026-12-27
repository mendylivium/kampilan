use shared::net::api;
use std::sync::mpsc::{Sender, channel};

pub enum Job {
    Heartbeat(api::Heartbeat),
    Result(api::MatchResult),
}

/// Hiwalay na thread para hindi maapektuhan ng mabagal na HTTP ang tick.
pub fn spawn(url: String, official: Option<String>) -> Sender<Job> {
    let (tx, rx) = channel::<Job>();
    std::thread::spawn(move || {
        let agent: ureq::Agent =
            ureq::Agent::config_builder().timeout_global(Some(std::time::Duration::from_secs(5))).build().into();
        let url = url.trim_end_matches('/').to_string();
        for job in rx {
            let (path, body) = match &job {
                Job::Heartbeat(h) => ("/v1/servers/heartbeat", serde_json::to_value(h)),
                Job::Result(r) => ("/v1/matches", serde_json::to_value(r)),
            };
            let mut req = agent.post(format!("{url}{path}"));
            if let Some(k) = &official {
                req = req.header("x-official-key", k);
            }
            if let Err(e) = req.send_json(body.expect("json")) {
                log::warn!("master {path}: {e}");
            }
        }
    });
    tx
}
