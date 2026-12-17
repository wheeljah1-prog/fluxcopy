//! The copy engine: copies each file to a `.fluxpart` temp file, verifies it,
//! then renames it into place. A crash leaves at most a `.fluxpart` file,
//! which the next run continues from where it stopped.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
        mpsc, Mutex,
    },
    thread,
    time::{Duration, SystemTime},
};

use clap::ValueEnum;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    hash::{hash_file, hash_file_from_disk, Algo, Hasher},
    journal::{unix_secs, Entry, Journal},
    plan::{FileJob, Plan},
};

/// Files at least this big are read on a separate thread while writing.
const PIPELINE_MIN: u64 = 16 * 1024 * 1024;
const PIPELINE_BUFFERS: usize = 4;
/// Files smaller than this are copied in place without a resumable temp file.
pub const DIRECT_MAX: u64 = 8 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Conflict {
    /// Keep the existing destination file
    Skip,
    /// Replace the existing destination file
    Overwrite,
    /// Replace only if the source is newer
    Newer,
}

/// Live progress, readable from another thread.
#[derive(Default)]
pub struct Counters {
    /// Bytes written so far (for progress display).
    pub bytes_done: AtomicU64,
    /// Bytes of files that finished copying.
    pub bytes_copied: AtomicU64,
    pub files_copied: AtomicU64,
    pub files_skipped: AtomicU64,
    pub files_failed: AtomicU64,
    /// Set from any thread to stop the job; files not started are left alone.
    pub cancel: AtomicBool,
}

pub struct EngineConfig {
    pub verify: Algo,
    pub threads: usize,
    pub buffer_size: usize,
    pub conflict: Conflict,
    pub resume: bool,
    pub retries: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct Failure {
    pub path: String,
    pub error: String,
}

enum Outcome {
    Copied(u64),
    Skipped,
    Failed(String),
    /// Stopped by [`Counters::cancel`]; a big file keeps its `.fluxpart` for resume.
    Cancelled,
}

pub fn execute(
    plan: &Plan,
    cfg: &EngineConfig,
    journal: &Journal,
    counters: &Counters,
) -> io::Result<Vec<Failure>> {
    for dir in &plan.dirs {
        fs::create_dir_all(dir)?;
    }
    let failures = Mutex::new(Vec::new());
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(cfg.threads.max(1))
        .build()
        .map_err(io::Error::other)?;
    pool.install(|| {
        plan.files.par_iter().for_each(|job| match copy_one(job, cfg, journal, counters) {
            Outcome::Copied(bytes) => {
                counters.files_copied.fetch_add(1, Relaxed);
                counters.bytes_copied.fetch_add(bytes, Relaxed);
            }
            Outcome::Skipped => {
                counters.files_skipped.fetch_add(1, Relaxed);
            }
            Outcome::Failed(error) => {
                counters.files_failed.fetch_add(1, Relaxed);
                if let Ok(mut f) = failures.lock() {
                    f.push(Failure { path: job.src.display().to_string(), error });
                }
            }
            Outcome::Cancelled => {}
        })
    });
    Ok(failures.into_inner().unwrap_or_default())
}

fn copy_one(job: &FileJob, cfg: &EngineConfig, journal: &Journal, c: &Counters) -> Outcome {
    if c.cancel.load(Relaxed) {
        return Outcome::Cancelled;
    }
    match copy_one_inner(job, cfg, journal, c) {
        Ok(outcome) => outcome,
        Err(_) if c.cancel.load(Relaxed) => Outcome::Cancelled,
        Err(e) => Outcome::Failed(e.to_string()),
    }
}

fn check_cancel(c: &Counters) -> io::Result<()> {
    if c.cancel.load(Relaxed) {
        Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled"))
    } else {
        Ok(())
    }
}

fn copy_one_inner(
    job: &FileJob,
    cfg: &EngineConfig,
    journal: &Journal,
    c: &Counters,
) -> io::Result<Outcome> {
    let meta = fs::metadata(&job.src)?;
    let mtime = meta.modified()?;
    let len = meta.len();

    if let Ok(dst_meta) = fs::metadata(&job.dst) {
        let dst_mtime = dst_meta.modified()?;
        if journal.resumed() && dst_meta.len() == len && dst_mtime == mtime {
            return Ok(Outcome::Skipped); // finished by the interrupted run
        }
        // A file this job was writing when it stopped is ours to replace.
        if !journal.written_by_this_job(dst_mtime) {
            match cfg.conflict {
                Conflict::Skip => return Ok(Outcome::Skipped),
                Conflict::Newer => {
                    if dst_mtime >= mtime {
                        return Ok(Outcome::Skipped);
                    }
                }
                Conflict::Overwrite => {}
            }
        }
        if dst_meta.permissions().readonly() {
            let mut perms = dst_meta.permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            perms.set_readonly(false);
            fs::set_permissions(&job.dst, perms)?;
        }
    }

    if len < DIRECT_MAX {
        return copy_direct(job, cfg, journal, c, len, mtime);
    }

    let part = part_path(&job.dst);
    let mut allow_resume = cfg.resume;
    let mut attempt = 0;
    let hash = loop {
        let mut offset = match fs::metadata(&part) {
            Ok(m) if allow_resume && m.len() <= len => m.len(),
            _ => 0,
        };
        // Checked even with verification off: never append to a wrong leftover.
        if offset > 0 && !prefix_matches(&job.src, &part, offset, cfg.buffer_size)? {
            offset = 0;
        }
        match copy_data(&job.src, &part, offset, len, cfg, c) {
            Ok(expected) => {
                if let Some(expected) = &expected {
                    let got = hash_file_from_disk(&part, cfg.verify, hash_buf(len, cfg))?.unwrap_or_default();
                    if &got != expected {
                        let _ = fs::remove_file(&part);
                        c.bytes_done.fetch_sub(len.min(c.bytes_done.load(Relaxed)), Relaxed);
                        if offset > 0 {
                            // The leftover partial file did not match the source: start over.
                            allow_resume = false;
                            continue;
                        }
                        return Ok(Outcome::Failed(format!(
                            "verification failed: source {expected}, destination {got}"
                        )));
                    }
                }
                break expected;
            }
            Err(e) if is_retryable(&e) && attempt < cfg.retries => {
                attempt += 1;
                allow_resume = false;
                // The retry starts from 0: take back the progress counted for
                // the bytes this attempt wrote.
                let wrote = fs::metadata(&part).map_or(0, |m| m.len()).saturating_sub(offset);
                c.bytes_done.fetch_sub(wrote.min(c.bytes_done.load(Relaxed)), Relaxed);
                thread::sleep(Duration::from_millis(250 * u64::from(attempt)));
            }
            Err(e) => return Err(e),
        }
    };

    OpenOptions::new()
        .write(true)
        .open(&part)?
        .set_times(fs::FileTimes::new().set_modified(mtime))?;
    fs::rename(&part, &job.dst)?;
    if meta.permissions().readonly() {
        fs::set_permissions(&job.dst, meta.permissions())?;
    }
    journal.record(&Entry {
        rel: job.rel.to_string_lossy().into_owned(),
        size: len,
        mtime: unix_secs(mtime),
        hash,
    });
    Ok(Outcome::Copied(len))
}

/// Small files: one OS copy call straight to the final name (no temp file +
/// rename, which costs more than the copy itself), then verify both sides.
/// A crash mid-copy leaves a file stamped with the job's own time, which the
/// journal recognises on resume.
fn copy_direct(
    job: &FileJob,
    cfg: &EngineConfig,
    journal: &Journal,
    c: &Counters,
    len: u64,
    mtime: SystemTime,
) -> io::Result<Outcome> {
    let rel = job.rel.to_string_lossy().into_owned();
    // Replacing an existing file: write beside it and swap at the end, so a
    // failed or interrupted copy never destroys the file that was there.
    // New files go straight to their name (cheaper; the journal covers crashes).
    let replacing = job.dst.exists();
    let target = if replacing { part_path(&job.dst) } else { job.dst.clone() };
    let mut attempt = 0;
    loop {
        // CopyFileExW on Windows: also keeps timestamps and attributes.
        match fs::copy(&job.src, &target) {
            Ok(_) => break,
            Err(e) if is_retryable(&e) && attempt < cfg.retries => {
                attempt += 1;
                thread::sleep(Duration::from_millis(250 * u64::from(attempt)));
            }
            Err(e) => {
                if replacing {
                    let _ = fs::remove_file(&target);
                }
                return Err(e);
            }
        }
    }
    #[cfg(not(windows))]
    OpenOptions::new()
        .write(true)
        .open(&target)?
        .set_times(fs::FileTimes::new().set_modified(mtime))?;
    c.bytes_done.fetch_add(len, Relaxed);

    let hash = hash_file(&job.src, cfg.verify, hash_buf(len, cfg))?;
    if let Some(expected) = &hash {
        let got = hash_file_from_disk(&target, cfg.verify, hash_buf(len, cfg))?.unwrap_or_default();
        if &got != expected {
            // A new file is removed; a replaced one keeps its old version.
            let _ = fs::remove_file(&target);
            return Ok(Outcome::Failed(format!(
                "verification failed: source {expected}, destination {got}"
            )));
        }
    }
    if replacing {
        fs::rename(&target, &job.dst)?;
    }
    journal.record(&Entry { rel, size: len, mtime: unix_secs(mtime), hash });
    Ok(Outcome::Copied(len))
}

/// Does the leftover `.fluxpart` start with the same `len` bytes as the source?
fn prefix_matches(src: &Path, part: &Path, len: u64, buf_size: usize) -> io::Result<bool> {
    let (mut a, mut b) = (open_source(src)?, File::open(part)?);
    let n = (len.min(buf_size as u64) as usize).max(1);
    let (mut x, mut y) = (vec![0u8; n], vec![0u8; n]);
    let mut left = len;
    while left > 0 {
        let want = left.min(n as u64) as usize;
        a.read_exact(&mut x[..want])?;
        b.read_exact(&mut y[..want])?;
        if x[..want] != y[..want] {
            return Ok(false);
        }
        left -= want as u64;
    }
    Ok(true)
}

fn hash_buf(len: u64, cfg: &EngineConfig) -> usize {
    (len.min(usize::MAX as u64) as usize).clamp(4096, cfg.buffer_size.max(4096))
}

/// Copy `src` into `part` starting at `offset`. Returns the source hash.
fn copy_data(
    src: &Path,
    part: &Path,
    offset: u64,
    len: u64,
    cfg: &EngineConfig,
    c: &Counters,
) -> io::Result<Option<String>> {
    let mut hasher = Hasher::new(cfg.verify);
    let mut input = open_source(src)?;
    let mut out = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(offset == 0)
        .open(part)?;

    if offset > 0 {
        // Resume: the hash must still cover the bytes copied last time.
        match hasher.as_mut() {
            Some(h) => {
                let mut buf = vec![0u8; cfg.buffer_size.min(offset as usize).max(4096)];
                let mut remaining = offset;
                while remaining > 0 {
                    let want = remaining.min(buf.len() as u64) as usize;
                    input.read_exact(&mut buf[..want])?;
                    h.update(&buf[..want]);
                    remaining -= want as u64;
                }
            }
            None => {
                input.seek(SeekFrom::Start(offset))?;
            }
        }
        out.set_len(offset)?;
        out.seek(SeekFrom::Start(offset))?;
        c.bytes_done.fetch_add(offset, Relaxed);
    }

    let remaining = len.saturating_sub(offset);
    if remaining >= PIPELINE_MIN {
        pump_pipelined(input, &mut out, &mut hasher, cfg.buffer_size, c)?;
    } else {
        let buf_len = (remaining as usize).clamp(4096, cfg.buffer_size.max(4096));
        pump_simple(&mut input, &mut out, &mut hasher, buf_len, c)?;
    }
    Ok(hasher.map(Hasher::finish))
}

fn pump_simple(
    input: &mut File,
    out: &mut File,
    hasher: &mut Option<Hasher>,
    buf_len: usize,
    c: &Counters,
) -> io::Result<()> {
    let mut buf = vec![0u8; buf_len];
    loop {
        check_cancel(c)?;
        let n = read_full(input, &mut buf)?;
        if n == 0 {
            return Ok(());
        }
        out.write_all(&buf[..n])?;
        if let Some(h) = hasher.as_mut() {
            h.update(&buf[..n]);
        }
        c.bytes_done.fetch_add(n as u64, Relaxed);
    }
}

/// Read on one thread, hash + write on this one, recycling a few large buffers.
fn pump_pipelined(
    input: File,
    out: &mut File,
    hasher: &mut Option<Hasher>,
    buf_len: usize,
    c: &Counters,
) -> io::Result<()> {
    let (full_tx, full_rx) = mpsc::sync_channel::<io::Result<(Vec<u8>, usize)>>(PIPELINE_BUFFERS);
    let (empty_tx, empty_rx) = mpsc::channel::<Vec<u8>>();
    for _ in 0..PIPELINE_BUFFERS {
        let _ = empty_tx.send(vec![0u8; buf_len.max(4096)]);
    }
    thread::scope(|s| -> io::Result<()> {
        // Owned here so an early error return drops them and wakes the reader.
        let empty_tx = empty_tx;
        let full_rx = full_rx;
        s.spawn(move || {
            let mut input = input;
            while let Ok(mut buf) = empty_rx.recv() {
                match read_full(&mut input, &mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        if full_tx.send(Ok((buf, n))).is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        let _ = full_tx.send(Err(e));
                        break;
                    }
                }
            }
        });
        for item in full_rx.iter() {
            check_cancel(c)?;
            let (buf, n) = item?;
            out.write_all(&buf[..n])?;
            if let Some(h) = hasher.as_mut() {
                h.update(&buf[..n]);
            }
            c.bytes_done.fetch_add(n as u64, Relaxed);
            let _ = empty_tx.send(buf);
        }
        Ok(())
    })
}

fn read_full(r: &mut File, buf: &mut [u8]) -> io::Result<usize> {
    let mut filled = 0;
    while filled < buf.len() {
        match r.read(&mut buf[filled..]) {
            Ok(0) => break,
            Ok(n) => filled += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(filled)
}

fn open_source(path: &Path) -> io::Result<File> {
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_FLAG_SEQUENTIAL_SCAN: u32 = 0x0800_0000;
        opts.custom_flags(FILE_FLAG_SEQUENTIAL_SCAN);
    }
    opts.open(path)
}

/// File locked by another program (Windows sharing/lock violation).
fn is_retryable(e: &io::Error) -> bool {
    cfg!(windows) && matches!(e.raw_os_error(), Some(32) | Some(33))
}

pub fn part_path(dst: &Path) -> PathBuf {
    let mut name = dst.file_name().unwrap_or_default().to_os_string();
    name.push(".fluxpart");
    dst.with_file_name(name)
}
