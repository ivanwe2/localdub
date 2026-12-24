//! The queue: videos and links waiting to be dubbed, one after another. This module is only the
//! data and its rules (what may change, what comes next); the server keeps it in memory, saves it
//! to `<home>/queue.json` and starts the runs and downloads it asks for.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::download::{Download, DownloadState};
use crate::job::{Job, JobState};
use crate::runs::RunSummary;
use crate::start::StartRequest;

/// Where an entry is in its life.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryState {
    /// Waiting for its turn (or for its link to be downloaded).
    Queued,
    /// Its link is being downloaded; the video comes when the download is done.
    Downloading,
    /// The engine is working on it.
    Running,
    /// The run stopped for a person (a review, or picking Shorts).
    Waiting,
    /// The run finished.
    Done,
    /// The run or the download failed; `error` says why.
    Failed,
}

impl EntryState {
    /// The state's name as the page and the file write it.
    pub fn as_str(&self) -> &'static str {
        match self {
            EntryState::Queued => "queued",
            EntryState::Downloading => "downloading",
            EntryState::Running => "running",
            EntryState::Waiting => "waiting",
            EntryState::Done => "done",
            EntryState::Failed => "failed",
        }
    }
}

/// The body of POST /api/queue: a video or a link, with the run's settings. Exactly one of
/// `video` and `url` is given; the checks are the server's, not this type's.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AddRequest {
    /// A video file inside the localdub home folder.
    #[serde(default)]
    pub video: Option<String>,
    /// A link the queue downloads first.
    #[serde(default)]
    pub url: Option<String>,
    pub channel: String,
    pub name: String,
    #[serde(default)]
    pub no_review: bool,
    #[serde(default)]
    pub shorts: u32,
    #[serde(default)]
    pub shorts_only: bool,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub target: Option<String>,
    #[serde(default)]
    pub speaker: Option<String>,
}

impl AddRequest {
    /// The run request these settings would start, with `video` as its video.
    pub fn start_request(&self, video: String) -> StartRequest {
        StartRequest {
            video,
            channel: self.channel.clone(),
            name: self.name.clone(),
            no_review: self.no_review,
            shorts: self.shorts,
            shorts_only: self.shorts_only,
            source: self.source.clone(),
            target: self.target.clone(),
            speaker: self.speaker.clone(),
        }
    }
}

/// One entry of the queue, as the page and `<home>/queue.json` see it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// "q" and a number that only goes up.
    pub id: String,
    pub name: String,
    pub channel: String,
    /// The video file, once there is one (a link gets it when its download is done).
    pub video: Option<String>,
    /// The link to download first, if the entry was added as a link.
    pub url: Option<String>,
    pub no_review: bool,
    pub shorts: u32,
    pub shorts_only: bool,
    pub source: Option<String>,
    pub target: Option<String>,
    pub speaker: Option<String>,
    pub state: EntryState,
    /// What the run waits for, when it is waiting: "review1", "review2" or "shorts".
    pub waiting_for: Option<String>,
    /// What went wrong, when it failed.
    pub error: Option<String>,
    /// When the entry was added (ms since 1970).
    pub added_ms: u64,
    /// When the job the queue started for this entry began (ms since 1970); it tells the queue's
    /// job from another one. Not saved: after a restart the entry is queued again.
    #[serde(skip)]
    pub job_started_ms: Option<u64>,
}

impl Entry {
    /// The POST /api/runs request for this entry; None while it has no video yet.
    pub fn start_request(&self) -> Option<StartRequest> {
        let video = self.video.clone()?;
        Some(StartRequest {
            video,
            channel: self.channel.clone(),
            name: self.name.clone(),
            no_review: self.no_review,
            shorts: self.shorts,
            shorts_only: self.shorts_only,
            source: self.source.clone(),
            target: self.target.clone(),
            speaker: self.speaker.clone(),
        })
    }

    /// The engine's options this entry asked for, as arguments to add to a `run <name>` command:
    /// `--no-review` and `--shorts N`. The engine reads them on every call and doesn't keep them.
    pub fn run_flags(&self) -> Vec<String> {
        let mut flags = Vec::new();
        if self.no_review {
            flags.push("--no-review".to_string());
        }
        if self.shorts > 0 {
            flags.push("--shorts".to_string());
            flags.push(self.shorts.to_string());
        }
        flags
    }

    /// Is the entry done once `run` has ended? A finished dub still missing its requested Shorts is
    /// not done: they are made in a later loop the engine doesn't count in `finished`.
    pub fn finished_with(&self, run: &RunSummary) -> bool {
        run.finished
            && run.waiting_for.is_none()
            && (self.shorts_only || self.shorts == 0 || !run.files.shorts.is_empty())
    }
}

/// The whole queue: the next id to give out and the entries in run order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Queue {
    pub next_id: u64,
    pub entries: Vec<Entry>,
}

impl Default for Queue {
    fn default() -> Queue {
        Queue {
            next_id: 1,
            entries: Vec::new(),
        }
    }
}

/// Why an entry can't be changed as asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueueError {
    /// No entry has that id.
    NotFound,
    /// The entry is in a state that doesn't allow it; the message says why.
    Conflict(String),
}

/// Reads `<home>/queue.json`. A missing file is an empty queue; a file that can't be read or isn't
/// a valid queue is renamed to `queue.json.broken` (kept for a look) and the queue starts empty.
pub fn load(home: &Path) -> Queue {
    let path = home.join("queue.json");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Queue::default(),
        Err(e) => {
            keep_aside(home, &e);
            return Queue::default();
        }
    };
    match serde_json::from_str::<Queue>(&text) {
        Ok(queue) => queue,
        Err(e) => {
            keep_aside(
                home,
                &std::io::Error::other(format!("not a valid queue ({e})")),
            );
            Queue::default()
        }
    }
}

/// Keeps an unreadable queue.json as queue.json.broken, with a warning saying why.
fn keep_aside(home: &Path, reason: &std::io::Error) {
    let path = home.join("queue.json");
    let broken = home.join("queue.json.broken");
    eprintln!(
        "warning: could not use {} ({reason}); keeping it as {}",
        path.display(),
        broken.display()
    );
    if let Err(e) = std::fs::rename(&path, &broken) {
        eprintln!("warning: could not rename {}: {e}", path.display());
    }
}

/// Writes the queue to `<home>/queue.json`: first `queue.json.tmp`, then renamed over the real
/// file, so a crash never leaves half a queue. The home folder is created first, so a fresh home
/// works too. Synchronous on purpose: the callers save inside the watch channel's lock, so saves
/// never overlap.
pub fn save(home: &Path, queue: &Queue) -> std::io::Result<()> {
    std::fs::create_dir_all(home)?;
    let tmp = home.join("queue.json.tmp");
    let path = home.join("queue.json");
    let json = serde_json::to_string_pretty(queue).map_err(std::io::Error::other)?;
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, &path)
}

impl Queue {
    /// Adds an entry at the end, in state "queued", with the next id. It does no validation.
    pub fn add(&mut self, req: AddRequest, now_ms: u64) -> Entry {
        let id = format!("q{}", self.next_id);
        self.next_id += 1;
        let entry = Entry {
            id,
            name: req.name,
            channel: req.channel,
            video: req.video,
            url: req.url,
            no_review: req.no_review,
            shorts: req.shorts,
            shorts_only: req.shorts_only,
            source: req.source,
            target: req.target,
            speaker: req.speaker,
            state: EntryState::Queued,
            waiting_for: None,
            error: None,
            added_ms: now_ms,
            job_started_ms: None,
        };
        self.entries.push(entry.clone());
        entry
    }

    /// Is there an entry with this run name?
    pub fn has_name(&self, name: &str) -> bool {
        self.entries.iter().any(|e| e.name == name)
    }

    /// The entry with this id, if there is one.
    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }

    /// Puts the entries in the order `ids` gives. Every current id must be there exactly once;
    /// otherwise nothing changes and the error says so.
    pub fn reorder(&mut self, ids: &[String]) -> Result<(), String> {
        let changed = || "the queue has changed: load it again".to_string();
        if ids.len() != self.entries.len() {
            return Err(changed());
        }
        let mut ordered: Vec<Entry> = Vec::with_capacity(ids.len());
        for id in ids {
            let Some(entry) = self.entries.iter().find(|e| &e.id == id) else {
                return Err(changed());
            };
            if ordered.iter().any(|e| &e.id == id) {
                return Err(changed());
            }
            ordered.push(entry.clone());
        }
        self.entries = ordered;
        Ok(())
    }

    /// Takes an entry out and returns it. A running or downloading entry can't be taken out.
    pub fn remove(&mut self, id: &str) -> Result<Entry, QueueError> {
        let index = self
            .entries
            .iter()
            .position(|e| e.id == id)
            .ok_or(QueueError::NotFound)?;
        match self.entries[index].state {
            EntryState::Running => {
                return Err(QueueError::Conflict(format!("'{id}' is running")));
            }
            EntryState::Downloading => {
                return Err(QueueError::Conflict(format!("'{id}' is downloading")));
            }
            _ => {}
        }
        Ok(self.entries.remove(index))
    }

    /// Puts a waiting or failed entry back in the queue, in its place, and returns it. The person
    /// calls this after approving the review or picking the Shorts.
    pub fn continue_entry(&mut self, id: &str) -> Result<Entry, QueueError> {
        let entry = self.entry_mut(id)?;
        match &entry.state {
            EntryState::Waiting | EntryState::Failed => {
                entry.state = EntryState::Queued;
                entry.waiting_for = None;
                entry.error = None;
                Ok(entry.clone())
            }
            other => Err(QueueError::Conflict(format!(
                "'{id}' is {}: only a waiting or failed entry can continue",
                other.as_str()
            ))),
        }
    }

    /// After a restart: a run or download that was going on is queued again (the engine resumes
    /// runs, yt-dlp resumes downloads).
    pub fn after_restart(&mut self) {
        for entry in &mut self.entries {
            if matches!(entry.state, EntryState::Running | EntryState::Downloading) {
                entry.state = EntryState::Queued;
                entry.job_started_ms = None;
            }
        }
    }

    /// Follows the job slot for the entry that is running. Returns true if it changed anything.
    ///
    /// If the job is the entry's own and has ended, the entry takes the job's outcome. If the slot
    /// holds no job or another job (the queue's job is gone), the entry is queued again so the
    /// queue looks at it once more.
    pub fn follow_job(&mut self, job: Option<&Job>) -> bool {
        let Some(entry) = self
            .entries
            .iter_mut()
            .find(|e| e.state == EntryState::Running)
        else {
            return false;
        };
        let ours = job.filter(|j| Some(j.started_ms) == entry.job_started_ms);
        let Some(job) = ours else {
            entry.state = EntryState::Queued;
            entry.job_started_ms = None;
            return true;
        };
        match job.state {
            JobState::Running => false,
            JobState::Done => {
                entry.state = EntryState::Done;
                entry.waiting_for = None;
                entry.error = None;
                entry.job_started_ms = None;
                true
            }
            JobState::Waiting => {
                entry.state = EntryState::Waiting;
                entry.waiting_for = job.waiting_for.as_ref().map(|w| w.kind.clone());
                entry.error = None;
                entry.job_started_ms = None;
                true
            }
            JobState::Failed => {
                entry.state = EntryState::Failed;
                entry.error = Some(
                    job.error
                        .clone()
                        .unwrap_or_else(|| "the run failed".to_string()),
                );
                entry.waiting_for = None;
                entry.job_started_ms = None;
                true
            }
        }
    }

    /// Follows the download slot for the entry that is downloading. Returns true if it changed
    /// anything.
    ///
    /// If the download is the entry's own and has ended, the entry gets its video (or the error).
    /// If the slot holds no download or another download, the entry is queued again so the queue
    /// looks at it once more.
    pub fn follow_download(&mut self, d: Option<&Download>) -> bool {
        let Some(entry) = self
            .entries
            .iter_mut()
            .find(|e| e.state == EntryState::Downloading)
        else {
            return false;
        };
        let ours = d.filter(|d| d.queue_entry.as_deref() == Some(entry.id.as_str()));
        let Some(d) = ours else {
            entry.state = EntryState::Queued;
            return true;
        };
        match d.state {
            DownloadState::Downloading => false,
            DownloadState::Done => {
                match &d.video {
                    Some(video) => {
                        entry.video = Some(video.path.clone());
                        entry.state = EntryState::Queued;
                        entry.error = None;
                    }
                    None => {
                        entry.state = EntryState::Failed;
                        entry.error = Some("the download finished without a video".to_string());
                    }
                }
                true
            }
            DownloadState::Failed => {
                entry.state = EntryState::Failed;
                entry.error = d.error.clone();
                true
            }
        }
    }

    /// The entry whose link should be downloaded now: none while one is downloading, else the
    /// first queued entry with a link and no video yet.
    pub fn next_download(&self) -> Option<&Entry> {
        if self
            .entries
            .iter()
            .any(|e| e.state == EntryState::Downloading)
        {
            return None;
        }
        self.entries
            .iter()
            .find(|e| e.state == EntryState::Queued && e.url.is_some() && e.video.is_none())
    }

    /// The entry to run now: none while one is running, else the first queued entry with a video,
    /// in list order.
    pub fn next_run(&self) -> Option<&Entry> {
        if self.entries.iter().any(|e| e.state == EntryState::Running) {
            return None;
        }
        self.entries
            .iter()
            .find(|e| e.state == EntryState::Queued && e.video.is_some())
    }

    /// The queue has started the entry's run as the job that began at `started_ms`.
    pub fn mark_running(&mut self, id: &str, started_ms: u64) -> Result<(), QueueError> {
        let entry = self.entry_mut(id)?;
        entry.state = EntryState::Running;
        entry.job_started_ms = Some(started_ms);
        entry.waiting_for = None;
        entry.error = None;
        Ok(())
    }

    /// The queue has started downloading the entry's link.
    pub fn mark_downloading(&mut self, id: &str) -> Result<(), QueueError> {
        let entry = self.entry_mut(id)?;
        entry.state = EntryState::Downloading;
        entry.error = None;
        Ok(())
    }

    /// The entry failed with this message.
    pub fn mark_failed(&mut self, id: &str, error: String) -> Result<(), QueueError> {
        let entry = self.entry_mut(id)?;
        entry.state = EntryState::Failed;
        entry.error = Some(error);
        entry.waiting_for = None;
        entry.job_started_ms = None;
        Ok(())
    }

    /// The entry is done.
    pub fn mark_done(&mut self, id: &str) -> Result<(), QueueError> {
        let entry = self.entry_mut(id)?;
        entry.state = EntryState::Done;
        entry.error = None;
        entry.waiting_for = None;
        entry.job_started_ms = None;
        Ok(())
    }

    /// The entry with this id, to change.
    fn entry_mut(&mut self, id: &str) -> Result<&mut Entry, QueueError> {
        self.entries
            .iter_mut()
            .find(|e| e.id == id)
            .ok_or(QueueError::NotFound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::WaitingFor;
    use crate::videos::Video;

    fn add_req(name: &str) -> AddRequest {
        AddRequest {
            video: Some(format!("/videos/{name}.mp4")),
            url: None,
            channel: "mychannel".into(),
            name: name.into(),
            no_review: false,
            shorts: 0,
            shorts_only: false,
            source: None,
            target: None,
            speaker: None,
        }
    }

    fn link_req(name: &str, url: &str) -> AddRequest {
        AddRequest {
            video: None,
            url: Some(url.into()),
            ..add_req(name)
        }
    }

    fn video(path: &str) -> Video {
        Video {
            name: path.rsplit('/').next().unwrap_or(path).to_string(),
            path: path.to_string(),
            bytes: 10,
        }
    }

    fn job(run: &str, started_ms: u64, state: JobState) -> Job {
        let mut job = Job::new(run);
        job.started_ms = started_ms;
        job.state = state;
        job
    }

    #[test]
    fn a_missing_file_is_an_empty_queue() {
        let home = tempfile::tempdir().unwrap();

        let queue = load(home.path());

        assert_eq!(queue, Queue::default());
        assert_eq!(queue.next_id, 1);
        assert!(queue.entries.is_empty());
    }

    #[test]
    fn a_broken_file_is_kept_aside_and_the_queue_starts_empty() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(home.path().join("queue.json"), "not a queue").unwrap();

        let queue = load(home.path());

        assert_eq!(queue, Queue::default());
        assert!(!home.path().join("queue.json").exists());
        assert_eq!(
            std::fs::read_to_string(home.path().join("queue.json.broken")).unwrap(),
            "not a queue"
        );
    }

    #[test]
    fn a_saved_queue_loads_back_the_same() {
        let home = tempfile::tempdir().unwrap();
        let mut queue = Queue::default();
        let mut req = add_req("market");
        req.no_review = true;
        req.shorts = 2;
        req.source = Some("bg".into());
        req.target = Some("en".into());
        req.speaker = Some("woman".into());
        queue.add(req, 1_766_000_000_000);
        queue.add(link_req("clip", "https://example.com/v"), 1_766_000_001_000);
        queue.mark_running("q1", 42).unwrap();

        save(home.path(), &queue).unwrap();
        let loaded = load(home.path());

        // the whole queue comes back: job_started_ms is skipped on purpose, so it's cleared here
        let mut expected = queue.clone();
        for entry in &mut expected.entries {
            entry.job_started_ms = None;
        }
        assert_eq!(loaded, expected);
    }

    #[test]
    fn an_unreadable_file_is_kept_aside_too() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(home.path().join("queue.json"), [0xff, 0xfe]).unwrap(); // not valid UTF-8

        let queue = load(home.path());

        assert_eq!(queue, Queue::default());
        assert!(!home.path().join("queue.json").exists());
        assert_eq!(
            std::fs::read(home.path().join("queue.json.broken")).unwrap(),
            [0xff, 0xfe]
        );
    }

    #[test]
    fn saving_creates_the_home_folder_first() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("not-created-yet");

        let mut queue = Queue::default();
        queue.add(add_req("market"), 1);
        save(&home, &queue).unwrap();

        assert_eq!(load(&home), queue);
    }

    #[test]
    fn an_entry_is_written_as_the_page_reads_it() {
        let mut queue = Queue::default();
        queue.add(add_req("market"), 1_766_000_000_000);
        queue.mark_running("q1", 42).unwrap();

        let json = serde_json::to_value(&queue).unwrap();

        assert_eq!(json["next_id"], 2);
        let entry = &json["entries"][0];
        assert_eq!(entry["id"], "q1");
        assert_eq!(entry["name"], "market");
        assert_eq!(entry["channel"], "mychannel");
        assert_eq!(entry["video"], "/videos/market.mp4");
        assert_eq!(entry["url"], serde_json::Value::Null);
        assert_eq!(entry["no_review"], false);
        assert_eq!(entry["shorts"], 0);
        assert_eq!(entry["shorts_only"], false);
        assert_eq!(entry["source"], serde_json::Value::Null);
        assert_eq!(entry["target"], serde_json::Value::Null);
        assert_eq!(entry["speaker"], serde_json::Value::Null);
        assert_eq!(entry["state"], "running");
        assert_eq!(entry["waiting_for"], serde_json::Value::Null);
        assert_eq!(entry["error"], serde_json::Value::Null);
        assert_eq!(entry["added_ms"], 1_766_000_000_000u64);
        assert!(entry.get("job_started_ms").is_none());
    }

    #[test]
    fn an_add_request_only_needs_a_name_and_a_channel() {
        let req: AddRequest = serde_json::from_str(
            r#"{"video": "/videos/market.mp4", "channel": "mychannel", "name": "market"}"#,
        )
        .unwrap();

        assert_eq!(req, add_req("market"));
        let link: AddRequest = serde_json::from_str(
            r#"{"url": "https://example.com/v", "channel": "mychannel", "name": "clip"}"#,
        )
        .unwrap();
        assert_eq!(link, link_req("clip", "https://example.com/v"));
    }

    #[test]
    fn an_added_entry_starts_queued_at_the_end() {
        let mut queue = Queue::default();

        let first = queue.add(add_req("market"), 100);
        let second = queue.add(link_req("clip", "https://example.com/v"), 200);

        assert_eq!(first.id, "q1");
        assert_eq!(first.state, EntryState::Queued);
        assert_eq!(first.added_ms, 100);
        assert_eq!(first.waiting_for, None);
        assert_eq!(first.error, None);
        assert_eq!(second.id, "q2");
        assert_eq!(queue.next_id, 3);
        assert_eq!(
            queue
                .entries
                .iter()
                .map(|e| e.id.as_str())
                .collect::<Vec<_>>(),
            ["q1", "q2"]
        );
    }

    #[test]
    fn ids_only_go_up_even_after_a_removal() {
        let mut queue = Queue::default();
        queue.add(add_req("one"), 1);
        queue.add(add_req("two"), 2);

        queue.remove("q1").unwrap();
        let third = queue.add(add_req("three"), 3);

        assert_eq!(third.id, "q3");
        assert_eq!(queue.next_id, 4);
        assert_eq!(queue.entries.len(), 2);
    }

    #[test]
    fn a_name_in_the_queue_is_found() {
        let mut queue = Queue::default();
        queue.add(add_req("market"), 1);

        assert!(queue.has_name("market"));
        assert!(!queue.has_name("other"));
    }

    #[test]
    fn an_entry_is_found_by_its_id() {
        let mut queue = Queue::default();
        queue.add(add_req("market"), 1);

        assert_eq!(queue.get("q1").map(|e| e.name.as_str()), Some("market"));
        assert_eq!(queue.get("q9"), None);
    }

    #[test]
    fn reorder_needs_every_id_once() {
        let mut queue = Queue::default();
        queue.add(add_req("one"), 1);
        queue.add(add_req("two"), 2);
        queue.add(add_req("three"), 3);
        let before = queue.clone();

        let ids = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(queue.reorder(&ids(&["q3", "q1"])).is_err());
        assert!(queue.reorder(&ids(&["q3", "q1", "q9"])).is_err());
        assert!(queue.reorder(&ids(&["q3", "q1", "q1"])).is_err());
        assert_eq!(queue, before, "a refused order changes nothing");

        queue.reorder(&ids(&["q3", "q1", "q2"])).unwrap();

        assert_eq!(
            queue
                .entries
                .iter()
                .map(|e| e.id.as_str())
                .collect::<Vec<_>>(),
            ["q3", "q1", "q2"]
        );
    }

    #[test]
    fn a_running_entry_cannot_be_taken_out() {
        let mut queue = Queue::default();
        queue.add(add_req("one"), 1);
        queue.add(link_req("two", "https://example.com/v"), 2);
        queue.add(add_req("three"), 3);
        queue.mark_running("q1", 10).unwrap();
        queue.mark_downloading("q2").unwrap();

        let running = queue.remove("q1").unwrap_err();
        let downloading = queue.remove("q2").unwrap_err();

        assert!(matches!(running, QueueError::Conflict(ref m) if m.contains("running")));
        assert!(matches!(downloading, QueueError::Conflict(ref m) if m.contains("downloading")));
        assert_eq!(queue.remove("q9"), Err(QueueError::NotFound));
        assert_eq!(queue.remove("q3").unwrap().name, "three");
        assert_eq!(queue.entries.len(), 2);
    }

    #[test]
    fn only_a_waiting_or_failed_entry_can_continue() {
        let mut queue = Queue::default();
        queue.add(add_req("one"), 1);
        queue.add(add_req("two"), 2);
        queue.add(add_req("three"), 3);
        queue.mark_running("q1", 10).unwrap();
        queue.entries[1].state = EntryState::Waiting;
        queue.entries[1].waiting_for = Some("review1".into());
        queue.entries[2].state = EntryState::Failed;
        queue.entries[2].error = Some("boom".into());

        assert!(matches!(
            queue.continue_entry("q1"),
            Err(QueueError::Conflict(_))
        ));
        assert_eq!(queue.continue_entry("q9"), Err(QueueError::NotFound));

        let waiting = queue.continue_entry("q2").unwrap();
        let failed = queue.continue_entry("q3").unwrap();

        assert_eq!(waiting.state, EntryState::Queued);
        assert_eq!(waiting.waiting_for, None);
        assert_eq!(failed.state, EntryState::Queued);
        assert_eq!(failed.error, None);
        assert_eq!(
            queue
                .entries
                .iter()
                .map(|e| e.id.as_str())
                .collect::<Vec<_>>(),
            ["q1", "q2", "q3"],
            "a continued entry keeps its place"
        );
    }

    #[test]
    fn a_run_that_needs_a_review_steps_aside() {
        let mut queue = Queue::default();
        queue.add(add_req("market"), 1);
        queue.mark_running("q1", 100).unwrap();
        let mut job = job("market", 100, JobState::Waiting);
        job.waiting_for = Some(WaitingFor {
            kind: "review1".into(),
            file: "/runs/market/review-1-transcript.txt".into(),
        });

        assert!(queue.follow_job(Some(&job)));

        let entry = queue.get("q1").unwrap();
        assert_eq!(entry.state, EntryState::Waiting);
        assert_eq!(entry.waiting_for.as_deref(), Some("review1"));
        assert_eq!(entry.error, None);
    }

    #[test]
    fn a_finished_run_is_done_and_a_failed_one_keeps_its_error() {
        let mut queue = Queue::default();
        queue.add(add_req("one"), 1);
        queue.add(add_req("two"), 2);
        queue.mark_running("q1", 100).unwrap();
        queue.mark_running("q2", 200).unwrap();

        assert!(queue.follow_job(Some(&job("one", 100, JobState::Done))));
        let mut failed = job("two", 200, JobState::Failed);
        failed.error = Some("in stage 'prep': no audio".into());
        assert!(queue.follow_job(Some(&failed)));

        assert_eq!(queue.get("q1").unwrap().state, EntryState::Done);
        assert_eq!(queue.get("q2").unwrap().state, EntryState::Failed);
        assert_eq!(
            queue.get("q2").unwrap().error.as_deref(),
            Some("in stage 'prep': no audio")
        );
    }

    #[test]
    fn a_failed_run_without_a_message_still_says_it_failed() {
        let mut queue = Queue::default();
        queue.add(add_req("market"), 1);
        queue.mark_running("q1", 100).unwrap();

        assert!(queue.follow_job(Some(&job("market", 100, JobState::Failed))));

        assert_eq!(
            queue.get("q1").unwrap().error.as_deref(),
            Some("the run failed")
        );
    }

    #[test]
    fn a_job_the_queue_did_not_start_changes_nothing() {
        let mut queue = Queue::default();
        queue.add(add_req("one"), 1);
        queue.add(add_req("two"), 2);
        queue.entries[0].state = EntryState::Waiting;
        queue.entries[0].waiting_for = Some("shorts".into());
        let before = queue.clone();
        let other = job("elsewhere", 500, JobState::Done);

        assert!(!queue.follow_job(Some(&other)));
        assert!(!queue.follow_job(None));
        assert_eq!(queue, before, "a waiting or queued entry stays as it is");
    }

    #[test]
    fn a_running_entry_whose_job_is_still_going_stays_running() {
        let mut queue = Queue::default();
        queue.add(add_req("market"), 1);
        queue.mark_running("q1", 100).unwrap();
        let before = queue.clone();

        assert!(!queue.follow_job(Some(&job("market", 100, JobState::Running))));

        assert_eq!(queue, before);
    }

    #[test]
    fn an_entry_whose_job_was_replaced_is_queued_again() {
        let mut queue = Queue::default();
        queue.add(add_req("market"), 1);
        queue.mark_running("q1", 100).unwrap();

        assert!(queue.follow_job(Some(&job("other", 200, JobState::Done))));

        let entry = queue.get("q1").unwrap();
        assert_eq!(entry.state, EntryState::Queued);
        assert_eq!(entry.job_started_ms, None);

        queue.mark_running("q1", 300).unwrap();
        assert!(queue.follow_job(None));
        assert_eq!(queue.get("q1").unwrap().state, EntryState::Queued);
        assert_eq!(queue.get("q1").unwrap().job_started_ms, None);
    }

    #[test]
    fn a_downloaded_link_gets_its_video() {
        let mut queue = Queue::default();
        queue.add(link_req("clip", "https://example.com/v"), 1);
        queue.mark_downloading("q1").unwrap();
        let mut d = Download::for_queue("https://example.com/v", "q1");
        assert!(!queue.follow_download(Some(&d)), "still downloading");
        d.finish(Ok(video("/videos/yt-abc-title.mp4")));

        assert!(queue.follow_download(Some(&d)));

        let entry = queue.get("q1").unwrap();
        assert_eq!(entry.video.as_deref(), Some("/videos/yt-abc-title.mp4"));
        assert_eq!(entry.state, EntryState::Queued);
        assert_eq!(entry.error, None);
    }

    #[test]
    fn a_download_that_fails_marks_the_entry_failed() {
        let mut queue = Queue::default();
        queue.add(link_req("clip", "https://example.com/v"), 1);
        queue.mark_downloading("q1").unwrap();
        let mut d = Download::for_queue("https://example.com/v", "q1");
        d.finish(Err("Video unavailable".into()));

        assert!(queue.follow_download(Some(&d)));

        let entry = queue.get("q1").unwrap();
        assert_eq!(entry.state, EntryState::Failed);
        assert_eq!(entry.error.as_deref(), Some("Video unavailable"));
        assert_eq!(entry.video, None);
    }

    #[test]
    fn an_entry_whose_download_was_replaced_is_queued_again() {
        let mut queue = Queue::default();
        queue.add(link_req("clip", "https://example.com/v"), 1);
        queue.mark_downloading("q1").unwrap();
        let page_download = Download::new("https://example.com/other");

        assert!(queue.follow_download(Some(&page_download)));
        assert_eq!(queue.get("q1").unwrap().state, EntryState::Queued);

        queue.mark_downloading("q1").unwrap();
        assert!(queue.follow_download(None));
        assert_eq!(queue.get("q1").unwrap().state, EntryState::Queued);
    }

    #[test]
    fn the_next_run_is_the_first_queued_entry_with_a_video() {
        let mut queue = Queue::default();
        queue.add(link_req("clip", "https://example.com/v"), 1);
        queue.add(add_req("one"), 2);
        queue.add(add_req("two"), 3);
        queue.entries[1].state = EntryState::Waiting;
        queue.entries[1].waiting_for = Some("review1".into());

        assert_eq!(queue.next_run().map(|e| e.id.as_str()), Some("q3"));
        assert_eq!(queue.next_download().map(|e| e.id.as_str()), Some("q1"));
    }

    #[test]
    fn nothing_starts_while_an_entry_is_running() {
        let mut queue = Queue::default();
        queue.add(add_req("one"), 1);
        queue.add(add_req("two"), 2);
        queue.add(link_req("clip", "https://example.com/v"), 3);

        queue.mark_running("q1", 100).unwrap();
        assert_eq!(queue.next_run(), None);
        assert_eq!(queue.next_download().map(|e| e.id.as_str()), Some("q3"));

        queue.mark_downloading("q3").unwrap();
        assert_eq!(queue.next_download(), None);
    }

    #[test]
    fn running_entries_are_queued_again_after_a_restart() {
        let mut queue = Queue::default();
        queue.add(add_req("one"), 1);
        queue.add(link_req("clip", "https://example.com/v"), 2);
        queue.add(add_req("two"), 3);
        queue.mark_running("q1", 100).unwrap();
        queue.mark_downloading("q2").unwrap();
        queue.entries[2].state = EntryState::Done;

        queue.after_restart();

        assert_eq!(queue.get("q1").unwrap().state, EntryState::Queued);
        assert_eq!(queue.get("q1").unwrap().job_started_ms, None);
        assert_eq!(queue.get("q2").unwrap().state, EntryState::Queued);
        assert_eq!(queue.get("q3").unwrap().state, EntryState::Done);
        assert_eq!(queue.next_run().map(|e| e.id.as_str()), Some("q1"));
    }

    #[test]
    fn the_options_go_on_the_engine_command_as_flags() {
        let mut queue = Queue::default();
        let mut req = add_req("market");
        req.no_review = true;
        req.shorts = 3;
        queue.add(req, 1);
        queue.add(add_req("plain"), 2);

        assert_eq!(
            queue.get("q1").unwrap().run_flags(),
            ["--no-review", "--shorts", "3"]
        );
        assert_eq!(queue.get("q2").unwrap().run_flags(), Vec::<String>::new());
    }

    #[test]
    fn a_finished_dub_still_missing_its_shorts_is_not_done() {
        let run = |shorts: &[&str]| RunSummary {
            name: "market".into(),
            channel: "mychannel".into(),
            created: "2026-01-01T00:00:00".into(),
            source: "/videos/market.mp4".into(),
            seconds: None,
            done: vec!["prep".to_string(), "mix".to_string()],
            timings: Default::default(),
            mode: "dub".into(),
            finished: true,
            files: crate::runs::RunFiles {
                shorts: shorts.iter().map(|s| s.to_string()).collect(),
                ..Default::default()
            },
            waiting_for: None,
            cost: None,
            models: Default::default(),
        };
        let mut queue = Queue::default();
        let mut req = add_req("market");
        req.shorts = 2;
        queue.add(req, 1);
        queue.add(add_req("plain"), 2);
        let mut shorts_only = add_req("clips");
        shorts_only.shorts_only = true;
        shorts_only.shorts = 2;
        queue.add(shorts_only, 3);

        assert!(!queue.get("q1").unwrap().finished_with(&run(&[])));
        assert!(queue.get("q1").unwrap().finished_with(&run(&["a.mp4"])));
        assert!(
            queue.get("q2").unwrap().finished_with(&run(&[])),
            "no Shorts asked for"
        );
        assert!(
            queue.get("q3").unwrap().finished_with(&run(&[])),
            "Shorts only has no dub to finish"
        );
    }

    #[test]
    fn an_entry_makes_the_run_request_from_its_fields() {
        let mut queue = Queue::default();
        let mut req = add_req("market");
        req.no_review = true;
        req.shorts = 3;
        req.shorts_only = true;
        req.source = Some("bg".into());
        req.target = Some("en".into());
        req.speaker = Some("man".into());
        queue.add(req, 1);
        queue.add(link_req("clip", "https://example.com/v"), 2);

        let run = queue.get("q1").unwrap().start_request().unwrap();

        assert_eq!(
            run,
            StartRequest {
                video: "/videos/market.mp4".into(),
                channel: "mychannel".into(),
                name: "market".into(),
                no_review: true,
                shorts: 3,
                shorts_only: true,
                source: Some("bg".into()),
                target: Some("en".into()),
                speaker: Some("man".into()),
            }
        );
        assert_eq!(
            queue.get("q2").unwrap().start_request(),
            None,
            "a link has no video yet"
        );
    }

    #[test]
    fn marking_an_entry_changes_its_state() {
        let mut queue = Queue::default();
        queue.add(add_req("market"), 1);

        queue.mark_running("q1", 100).unwrap();
        assert_eq!(queue.get("q1").unwrap().state, EntryState::Running);
        assert_eq!(queue.get("q1").unwrap().job_started_ms, Some(100));
        queue.mark_failed("q1", "boom".into()).unwrap();
        assert_eq!(queue.get("q1").unwrap().state, EntryState::Failed);
        assert_eq!(queue.get("q1").unwrap().error.as_deref(), Some("boom"));
        queue.mark_done("q1").unwrap();
        assert_eq!(queue.get("q1").unwrap().state, EntryState::Done);
        assert_eq!(queue.get("q1").unwrap().error, None);
        assert_eq!(queue.mark_done("q9"), Err(QueueError::NotFound));
    }
}
