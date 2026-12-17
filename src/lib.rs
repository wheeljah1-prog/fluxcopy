//! FluxCopy: fast, verified, resumable file copy.

pub mod engine;
pub mod hash;
pub mod journal;
pub mod plan;
pub mod storage;

use std::{
    path::{Path, PathBuf},
    sync::atomic::Ordering::Relaxed,
    time::Instant,
};

use anyhow::{Context, Result};
use globset::{Glob, GlobSetBuilder};
use serde::Serialize;

pub use engine::{Conflict, Counters, Failure};
pub use hash::Algo;
pub use plan::Plan;
pub use storage::StorageKind;

#[derive(Clone, Debug)]
pub struct CopyOptions {
    /// `None` = automatic: see [`auto_verify`].
    pub verify: Option<Algo>,
    /// Files copied at once; `None` picks from the storage type.
    pub threads: Option<usize>,
    pub buffer_size: usize,
    pub conflict: Conflict,
    /// Continue an interrupted job (journal + `.fluxpart` files).
    pub resume: bool,
    /// Retries for files locked by another program.
    pub retries: u32,
    pub excludes: Vec<String>,
    /// Where journals live; `None` uses `%LOCALAPPDATA%\FluxCopy\journals`.
    pub journal_dir: Option<PathBuf>,
    pub dry_run: bool,
}

impl Default for CopyOptions {
    fn default() -> Self {
        Self {
            verify: None,
            threads: None,
            buffer_size: 4 * 1024 * 1024,
            conflict: Conflict::Skip,
            resume: true,
            retries: 3,
            excludes: Vec::new(),
            journal_dir: None,
            dry_run: false,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub files_total: usize,
    pub files_copied: u64,
    pub files_skipped: u64,
    pub files_failed: u64,
    pub files_excluded: usize,
    pub symlinks_skipped: usize,
    pub bytes_total: u64,
    pub bytes_copied: u64,
    pub seconds: f64,
    pub mib_per_s: f64,
    pub source_storage: StorageKind,
    pub dest_storage: StorageKind,
    pub threads: usize,
    pub verify: Algo,
    /// The verify algorithm was chosen automatically.
    pub verify_auto: bool,
    pub dry_run: bool,
    /// Stopped by the user; run again to continue.
    pub cancelled: bool,
    pub failures: Vec<Failure>,
}

/// Automatic verification: on for destinations where silent corruption is a
/// real risk (USB/SD, spinning disks, network shares, unknown), off for local
/// SSDs, where re-reading each fresh file mostly costs time (Defender scans it).
pub fn auto_verify(dest: StorageKind) -> Algo {
    match dest {
        StorageKind::Ssd => Algo::None,
        StorageKind::Hdd | StorageKind::Removable | StorageKind::Network | StorageKind::Unknown => {
            Algo::Xxh3
        }
    }
}

/// Scan the sources and list what will be copied.
pub fn prepare(sources: &[PathBuf], dest: &Path, opts: &CopyOptions) -> Result<Plan> {
    let mut builder = GlobSetBuilder::new();
    for pattern in &opts.excludes {
        builder.add(Glob::new(pattern).with_context(|| format!("bad exclude pattern {pattern}"))?);
    }
    plan::build(sources, dest, &builder.build()?)
}

/// Copy everything in `plan`. Counters can be read from another thread for progress.
pub fn execute(
    plan: &Plan,
    sources: &[PathBuf],
    dest: &Path,
    opts: &CopyOptions,
    counters: &Counters,
) -> Result<Report> {
    let source_storage = sources.first().map_or(StorageKind::Unknown, |s| storage::detect(s));
    let dest_storage = storage::detect(dest);
    let threads = opts
        .threads
        .unwrap_or_else(|| {
            source_storage
                .default_parallelism()
                .min(dest_storage.default_parallelism())
        })
        .max(1);
    let verify = opts.verify.unwrap_or_else(|| auto_verify(dest_storage));

    let start = Instant::now();
    let mut failures = Vec::new();
    if !opts.dry_run {
        let dir = opts.journal_dir.clone().unwrap_or_else(journal::default_dir);
        let journal = journal::Journal::open(journal::journal_path(&dir, sources, dest), opts.resume)
            .context("cannot open the job journal")?;
        let cfg = engine::EngineConfig {
            verify,
            threads,
            buffer_size: opts.buffer_size,
            conflict: opts.conflict,
            resume: opts.resume,
            retries: opts.retries,
        };
        failures = engine::execute(plan, &cfg, &journal, counters)?;
        if failures.is_empty() && !counters.cancel.load(Relaxed) {
            journal.remove();
        }
    }
    let seconds = start.elapsed().as_secs_f64();
    let bytes_copied = counters.bytes_copied.load(Relaxed);
    Ok(Report {
        files_total: plan.files.len(),
        files_copied: counters.files_copied.load(Relaxed),
        files_skipped: counters.files_skipped.load(Relaxed),
        files_failed: counters.files_failed.load(Relaxed),
        files_excluded: plan.excluded,
        symlinks_skipped: plan.symlinks_skipped,
        bytes_total: plan.total_bytes,
        bytes_copied,
        seconds,
        mib_per_s: if seconds > 0.0 {
            bytes_copied as f64 / 1_048_576.0 / seconds
        } else {
            0.0
        },
        source_storage,
        dest_storage,
        threads,
        verify,
        verify_auto: opts.verify.is_none(),
        dry_run: opts.dry_run,
        cancelled: counters.cancel.load(Relaxed),
        failures,
    })
}

/// `prepare` + `execute` in one call.
pub fn run_copy(sources: &[PathBuf], dest: &Path, opts: &CopyOptions) -> Result<Report> {
    let plan = prepare(sources, dest, opts)?;
    execute(&plan, sources, dest, opts, &Counters::default())
}
