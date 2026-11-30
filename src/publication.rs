//! Bounded public transport and machine-owned publication. No deployment identity is hard-coded.
use crate::{Error, Result, model::*, require};
use base64::{Engine, engine::general_purpose::STANDARD};
use chrono::{DateTime, Utc};
use reqwest::{Method, blocking::Client};
use serde_json::{Value, json};
use std::{
    io::Read,
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

pub struct Reading {
    pub value: Value,
    pub next: bool,
}
pub trait Api: Sync {
    fn get(&self, path: &str, query: &[(&str, String)]) -> Result<Reading>;
    fn write(&self, _path: &str, _value: Value, _method: Method) -> Result<Value> {
        Err(Error::Contract("read-only API".into()))
    }
}
pub struct GithubApi {
    client: Client,
    token: String,
    budget: usize,
    requests: AtomicUsize,
    write_repository: Option<String>,
}
impl GithubApi {
    pub fn new(token: String, budget: usize, write_repository: Option<String>) -> Result<Self> {
        require(
            write_repository.as_deref().is_none_or(crate::repository),
            "invalid publication repository",
        )?;
        Ok(Self {
            client: Client::builder()
                .timeout(Duration::from_secs(25))
                .redirect(reqwest::redirect::Policy::none())
                .user_agent("ai-org-live-harness/0.2")
                .build()
                .map_err(|_| Error::Source("HTTP initialization failed".into()))?,
            token,
            budget,
            requests: AtomicUsize::new(0),
            write_repository,
        })
    }
    pub fn requests(&self) -> usize {
        self.requests.load(Ordering::Relaxed)
    }
    fn reserve(&self) -> Result<()> {
        self.requests
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| {
                (n < self.budget).then_some(n + 1)
            })
            .map(|_| ())
            .map_err(|_| Error::Source("collection request budget reached".into()))
    }
    pub fn public_bytes(&self, url: &str, limit: u64) -> Result<Vec<u8>> {
        require(url.starts_with("https://"), "public source requires HTTPS")?;
        let response = self
            .client
            .get(url)
            .send()
            .map_err(|_| Error::Source("public source unavailable".into()))?;
        require(
            response.status().is_success(),
            "public source returned unsuccessful status",
        )?;
        bounded(response, limit)
    }
}
fn bounded(response: reqwest::blocking::Response, limit: u64) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    response.take(limit + 1).read_to_end(&mut bytes)?;
    require(bytes.len() as u64 <= limit, "response exceeds byte bound")?;
    Ok(bytes)
}
impl Api for GithubApi {
    fn get(&self, path: &str, query: &[(&str, String)]) -> Result<Reading> {
        require(
            path.starts_with('/') && !path.starts_with("//") && !path.contains(['?', '#', '\\']),
            "invalid GitHub API path",
        )?;
        self.reserve()?;
        for attempt in 0..2 {
            let mut request = self
                .client
                .get(format!("https://api.github.com{path}"))
                .query(query)
                .header("Accept", "application/vnd.github+json")
                .header("X-GitHub-Api-Version", "2022-11-28");
            if !self.token.is_empty() {
                request = request.bearer_auth(&self.token);
            }
            match request.send() {
                Ok(response) => {
                    let status = response.status();
                    if attempt == 0 && matches!(status.as_u16(), 502..=504) {
                        continue;
                    }
                    if !status.is_success() {
                        return Err(Error::Source(format!("GitHub HTTP {}", status.as_u16())));
                    }
                    let next = response
                        .headers()
                        .get("link")
                        .and_then(|v| v.to_str().ok())
                        .is_some_and(|v| v.contains("rel=\"next\""));
                    return Ok(Reading {
                        value: serde_json::from_slice(&bounded(response, 32 * 1024 * 1024)?)?,
                        next,
                    });
                }
                Err(_) if attempt == 0 => continue,
                Err(_) => return Err(Error::Source("GitHub request unavailable".into())),
            }
        }
        unreachable!()
    }
    fn write(&self, path: &str, value: Value, method: Method) -> Result<Value> {
        let repo = self
            .write_repository
            .as_ref()
            .ok_or_else(|| Error::Contract("read-only API".into()))?;
        require(
            path.starts_with(&format!("/repos/{repo}/git/")),
            "publication outside registered repository",
        )?;
        self.reserve()?;
        // Mutations are never blindly retried after an ambiguous transport failure.
        let response = self
            .client
            .request(method, format!("https://api.github.com{path}"))
            .bearer_auth(&self.token)
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .json(&value)
            .send()
            .map_err(|_| Error::Source("GitHub publication outcome unknown".into()))?;
        if !response.status().is_success() {
            return Err(Error::Source(format!(
                "GitHub publication HTTP {}",
                response.status().as_u16()
            )));
        }
        Ok(serde_json::from_slice(&bounded(
            response,
            8 * 1024 * 1024,
        )?)?)
    }
}
pub fn recovery(api: &impl Api, repo: &str, branch: &str, file: &str) -> Result<Value> {
    let mut value = api
        .get(
            &format!("/repos/{repo}/contents/{file}"),
            &[("ref", branch.into())],
        )?
        .value;
    if value["encoding"] != "base64" {
        value = api
            .get(
                &format!(
                    "/repos/{repo}/git/blobs/{}",
                    value["sha"]
                        .as_str()
                        .ok_or_else(|| Error::Source("missing recovery blob".into()))?
                ),
                &[],
            )?
            .value;
    }
    let encoded: String = value["content"]
        .as_str()
        .ok_or_else(|| Error::Source("missing recovery content".into()))?
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let bytes = STANDARD
        .decode(encoded)
        .map_err(|_| Error::Source("invalid recovery encoding".into()))?;
    require(bytes.len() <= 64 * 1024 * 1024, "recovery exceeds bound")?;
    Ok(serde_json::from_slice(&bytes)?)
}
pub fn validate_public_checkpoint(config: &Config, state: &Checkpoint) -> Result<()> {
    crate::validate_config(config)?;
    require(
        config.sources.iter().all(|s| {
            s.runtime.is_none()
                && matches!(
                    s.kind,
                    SourceKind::GithubActions
                        | SourceKind::GithubIssues
                        | SourceKind::GithubPulls
                        | SourceKind::GithubComments
                        | SourceKind::GithubReviews
                )
        }),
        "public recovery accepts GitHub-only sources",
    )?;
    require(
        state.schema == STATE_SCHEMA && state.organization == config.organization.id,
        "unexpected recovery identity",
    )?;
    for event in state
        .heads
        .values()
        .map(|h| &h.event)
        .chain(state.recent.iter())
    {
        require(
            config.sources.iter().any(|s| s.id == event.source)
                && !matches!(event.kind, ActivityKind::Session | ActivityKind::Delivery),
            "runtime/foreign record in public recovery",
        )?;
        require(
            event
                .actor
                .as_ref()
                .is_none_or(|a| a.kind == ActorKind::Account && a.tool.is_none()),
            "runtime attribution in public recovery",
        )?;
    }
    Ok(())
}
#[derive(Default)]
pub struct PointerPublisher {
    head: Option<String>,
    checked: bool,
}
impl PointerPublisher {
    fn head(api: &impl Api, base: &str, branch: &str) -> Result<Option<String>> {
        match api.get(&format!("{base}/git/ref/heads/{branch}"), &[]) {
            Ok(row) => Ok(Some(
                row.value["object"]["sha"]
                    .as_str()
                    .ok_or_else(|| Error::Source("missing publication head".into()))?
                    .into(),
            )),
            Err(Error::Source(reason)) if reason == "GitHub HTTP 404" => Ok(None),
            Err(error) => Err(error),
        }
    }
    pub fn publish(
        &mut self,
        api: &impl Api,
        repo: &str,
        branch: &str,
        marker: &str,
        message: &str,
        files: &[(&str, String)],
    ) -> Result<()> {
        require(
            crate::repository(repo)
                && !["main", "master", "dev"].contains(&branch)
                && !branch.contains(['.', '/', '\\', ' '])
                && !branch.is_empty(),
            "invalid machine-owned pointer",
        )?;
        require(
            !marker.is_empty() && message.starts_with(marker),
            "missing publication ownership marker",
        )?;
        let base = format!("/repos/{repo}");
        let current = Self::head(api, &base, branch)?;
        require(
            !self.checked || current == self.head,
            "pointer changed by another writer; refusing overwrite",
        )?;
        if !self.checked
            && let Some(head) = &current
        {
            let commit = api.get(&format!("{base}/git/commits/{head}"), &[])?.value;
            require(
                commit["message"]
                    .as_str()
                    .is_some_and(|m| m.starts_with(marker))
                    && commit["parents"].as_array().is_some_and(Vec::is_empty),
                "branch is not an owned orphan observation pointer",
            )?;
        }
        let mut entries = Vec::new();
        for (path, content) in files {
            require(
                !path.is_empty()
                    && !path.starts_with('/')
                    && !path
                        .split('/')
                        .any(|p| ["", ".", "..", ".git"].contains(&p)),
                "invalid publication file",
            )?;
            entries.push(json!({"path":path,"mode":"100644","type":"blob","content":content}));
        }
        let tree = api.write(
            &format!("{base}/git/trees"),
            json!({"tree":entries}),
            Method::POST,
        )?;
        let commit = api.write(
            &format!("{base}/git/commits"),
            json!({"message":message,"tree":tree["sha"],"parents":[]}),
            Method::POST,
        )?;
        // Close the preparation window before updating; GitHub concurrency remains the single-writer gate.
        require(
            Self::head(api, &base, branch)? == current,
            "pointer changed during publication preparation",
        )?;
        if current.is_some() {
            api.write(
                &format!("{base}/git/refs/heads/{branch}"),
                json!({"sha":commit["sha"],"force":true}),
                Method::PATCH,
            )?;
        } else {
            api.write(
                &format!("{base}/git/refs"),
                json!({"ref":format!("refs/heads/{branch}"),"sha":commit["sha"]}),
                Method::POST,
            )?;
        }
        self.head = Some(
            commit["sha"]
                .as_str()
                .ok_or_else(|| Error::Source("missing published commit".into()))?
                .into(),
        );
        self.checked = true;
        Ok(())
    }
}
pub fn recent_successes(runs: &[Value], now: DateTime<Utc>, current: Option<u64>) -> usize {
    runs.iter()
        .filter(|r| {
            r["conclusion"] == "success"
                && r["id"].as_u64().is_none_or(|id| Some(id) != current)
                && r["updated_at"]
                    .as_str()
                    .or(r["created_at"].as_str())
                    .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                    .is_some_and(|t| t.timestamp() >= now.timestamp() - 3600)
        })
        .count()
}
