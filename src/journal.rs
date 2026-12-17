//! Record of a running job, so an interrupted job can continue.
//!
//! Lines, one JSON object each:
//! - first line, [`Header`]: when the job's current run started;
//! - [`Entry`]: a file finished (buffered: losing the tail in a crash only
//!   means those files are re-checked by size and timestamp);
//! - `{"run_started": t}`: a later run continued the job;
//! - `{"alive": t}`: the run was still writing at `t` (at most every 2 s);
//! - `{"window": [from, to]}`: when an earlier, abandoned run of this job was
//!   active (kept when a job is started over, until it finishes).
//!
//! From these, each run that stopped early has an activity window. A
//! destination file whose modification time falls in one of them and does not
//! match its source is a half-copied leftover of that run, and gets replaced
//! whatever the conflict mode. (Finished copies carry the source's own
//! timestamp.) Files modified outside every window, such as ones the user
//! edited between runs, are the user's.

use std::{
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, BufWriter, Write},
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Entry {
    pub rel: String,
    pub size: u64,
    /// Source modification time, Unix seconds.
    pub mtime: i64,
    #[serde(default)]
    pub hash: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct Header {
    /// Unix seconds when the current run of the job started.
    pub started_at: i64,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Line {
    Entry(Entry),
    Run { run_started: i64 },
    Alive { alive: i64 },
    Window { window: (i64, i64) },
}

/// Slack around a run's window, for writes still in flight when it stopped
/// and for timestamp rounding.
const SLACK_SECS: i64 = 120;
/// Note that the run is alive at most this often.
const ALIVE_EVERY: Duration = Duration::from_secs(2);

pub struct Journal {
    path: PathBuf,
    file: Mutex<(BufWriter<File>, Instant)>,
    /// When earlier runs that stopped early were writing (Unix seconds).
    windows: Vec<(i64, i64)>,
    resumed: bool,
    finished_before: usize,
}

impl Journal {
    /// With `resume`, an unfinished journal for the same job is continued;
    /// otherwise a new job starts now. Either way, the activity windows of
    /// runs that stopped early are kept, so their leftovers are recognised.
    pub fn open(path: PathBuf, resume: bool) -> std::io::Result<Self> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let now = unix_secs(SystemTime::now());
        let earlier = read_existing(&path);
        let windows = earlier.as_ref().map(|e| e.windows.clone()).unwrap_or_default();
        let resumed = resume && earlier.is_some();
        let finished_before = if resumed { earlier.map_or(0, |e| e.finished) } else { 0 };

        let file = if resumed {
            let mut f = OpenOptions::new().append(true).open(&path)?;
            writeln!(f, "{}", serde_json::to_string(&Line::Run { run_started: now })?)?;
            f
        } else {
            let mut f = File::create(&path)?;
            writeln!(f, "{}", serde_json::to_string(&Header { started_at: now })?)?;
            for &window in &windows {
                writeln!(f, "{}", serde_json::to_string(&Line::Window { window })?)?;
            }
            f
        };
        Ok(Self {
            path,
            file: Mutex::new((BufWriter::new(file), Instant::now())),
            windows,
            resumed,
            finished_before,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// True when continuing an interrupted job.
    pub fn resumed(&self) -> bool {
        self.resumed
    }

    /// Files recorded as finished by the interrupted run.
    pub fn finished_before(&self) -> usize {
        self.finished_before
    }

    /// Was a file with this modification time written by a run of this job
    /// that stopped early? Each run's window is bounded on both sides, so a
    /// file edited between runs is treated as the user's, not as a leftover.
    pub fn written_by_this_job(&self, modified: SystemTime) -> bool {
        let t = unix_secs(modified);
        self.windows.iter().any(|&(from, to)| t >= from && t <= to + SLACK_SECS)
    }

    pub fn record(&self, entry: &Entry) {
        if let (Ok(line), Ok(mut guard)) = (serde_json::to_string(entry), self.file.lock()) {
            let (f, last_alive) = &mut *guard;
            let _ = writeln!(f, "{line}");
            if last_alive.elapsed() >= ALIVE_EVERY {
                let alive = unix_secs(SystemTime::now());
                if let Ok(mark) = serde_json::to_string(&Line::Alive { alive }) {
                    let _ = writeln!(f, "{mark}");
                }
                let _ = f.flush();
                *last_alive = Instant::now();
            }
        }
    }

    /// Delete the journal after a job finished with no failures.
    pub fn remove(self) {
        drop(self.file);
        let _ = fs::remove_file(&self.path);
    }
}

struct Existing {
    windows: Vec<(i64, i64)>,
    finished: usize,
}

fn read_existing(path: &Path) -> Option<Existing> {
    let file = File::open(path).ok()?;
    // The last run was writing at least until the journal was last modified.
    let modified = unix_secs(file.metadata().ok()?.modified().ok()?);
    let mut lines = BufReader::new(file).lines().map_while(Result::ok);
    let header: Header = serde_json::from_str(&lines.next()?).ok()?;

    let mut windows = Vec::new();
    let mut run = (header.started_at, header.started_at);
    let mut finished = 0;
    for line in lines {
        match serde_json::from_str::<Line>(&line) {
            Ok(Line::Entry(_)) => finished += 1,
            Ok(Line::Alive { alive }) => run.1 = run.1.max(alive),
            Ok(Line::Run { run_started }) => {
                windows.push(run);
                run = (run_started, run_started);
            }
            Ok(Line::Window { window }) => windows.push(window),
            Err(_) => {} // a line cut short by a crash
        }
    }
    run.1 = run.1.max(modified);
    windows.push(run);
    Some(Existing { windows, finished })
}

pub fn unix_secs(t: SystemTime) -> i64 {
    match t.duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_secs() as i64,
        Err(e) => -(e.duration().as_secs() as i64),
    }
}

/// Same sources + destination -> same journal file.
pub fn journal_path(dir: &Path, sources: &[PathBuf], dest: &Path) -> PathBuf {
    let mut h = blake3::Hasher::new();
    for s in sources {
        h.update(s.to_string_lossy().as_bytes());
        h.update(b"\0");
    }
    h.update(dest.to_string_lossy().as_bytes());
    let hex = h.finalize().to_hex();
    dir.join(format!("{}.jsonl", &hex[..16]))
}

pub fn default_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("FluxCopy")
        .join("journals")
}
