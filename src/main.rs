use std::{
    io::IsTerminal,
    path::PathBuf,
    process::ExitCode,
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};

use clap::{Parser, Subcommand, ValueEnum};
use fluxcopy::{hash::hash_file, Algo, Conflict, CopyOptions, Counters, Report};

#[derive(Parser)]
#[command(name = "fluxcopy", version, about = "Fast, verified, resumable file copy")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Copy files and folders into a destination folder (last path)
    Copy {
        /// Sources, then the destination folder
        #[arg(required = true, num_args = 2..)]
        paths: Vec<PathBuf>,
        /// Re-read each copied file and compare hashes. auto: on for USB/SD,
        /// HDD and network destinations, off for local SSDs
        #[arg(long, value_enum, default_value_t = VerifyArg::Auto)]
        verify: VerifyArg,
        /// Files copied at once (default: chosen from the drive type)
        #[arg(short = 'j', long)]
        threads: Option<usize>,
        /// Read/write buffer size in MiB
        #[arg(long, default_value_t = 4)]
        buffer_mib: usize,
        /// What to do when a destination file already exists
        #[arg(long, value_enum, default_value_t = Conflict::Skip)]
        on_conflict: Conflict,
        /// Skip files or folders matching this glob (repeatable), e.g. -x "*.tmp"
        #[arg(short = 'x', long = "exclude")]
        excludes: Vec<String>,
        /// Ignore any interrupted earlier run and start over
        #[arg(long)]
        fresh: bool,
        /// Retries for files locked by another program
        #[arg(long, default_value_t = 3)]
        retries: u32,
        /// Print the final report as JSON
        #[arg(long)]
        json: bool,
        /// List what would be copied without copying
        #[arg(long)]
        dry_run: bool,
    },
    /// Print the hash of a file
    Hash {
        file: PathBuf,
        #[arg(short, long, value_enum, default_value_t = Algo::Blake3)]
        algo: Algo,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum VerifyArg {
    /// Decide from the destination drive type
    Auto,
    /// Never verify
    None,
    /// xxHash3-128: fastest
    Xxh3,
    /// BLAKE3: fast cryptographic hash
    Blake3,
    /// SHA-256: slowest, widely recognised
    Sha256,
}

impl VerifyArg {
    fn algo(self) -> Option<Algo> {
        match self {
            VerifyArg::Auto => None,
            VerifyArg::None => Some(Algo::None),
            VerifyArg::Xxh3 => Some(Algo::Xxh3),
            VerifyArg::Blake3 => Some(Algo::Blake3),
            VerifyArg::Sha256 => Some(Algo::Sha256),
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::from(2)
        }
    }
}

fn run() -> anyhow::Result<ExitCode> {
    match Cli::parse().cmd {
        Cmd::Hash { file, algo } => {
            match hash_file(&file, algo, 4 << 20)? {
                Some(h) => println!("{h}  {}", file.display()),
                None => println!("(algorithm 'none' produces no hash)"),
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Copy {
            mut paths,
            verify,
            threads,
            buffer_mib,
            on_conflict,
            excludes,
            fresh,
            retries,
            json,
            dry_run,
        } => {
            let dest = paths.pop().expect("clap requires at least two paths");
            let opts = CopyOptions {
                verify: verify.algo(),
                threads,
                buffer_size: buffer_mib.max(1) * 1024 * 1024,
                conflict: on_conflict,
                resume: !fresh,
                retries,
                excludes,
                journal_dir: None,
                dry_run,
            };
            let plan = fluxcopy::prepare(&paths, &dest, &opts)?;
            let counters = Arc::new(Counters::default());
            let done = Arc::new(AtomicBool::new(false));
            let ticker = (!json && !dry_run && std::io::stderr().is_terminal()).then(|| {
                let (counters, done) = (counters.clone(), done.clone());
                let (total_files, total_bytes) = (plan.files.len() as u64, plan.total_bytes);
                thread::spawn(move || progress_loop(&counters, &done, total_files, total_bytes))
            });

            let report = fluxcopy::execute(&plan, &paths, &dest, &opts, &counters);
            done.store(true, Relaxed);
            if let Some(t) = ticker {
                let _ = t.join();
            }
            let report = report?;

            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                print_summary(&report);
            }
            Ok(if report.files_failed > 0 { ExitCode::from(1) } else { ExitCode::SUCCESS })
        }
    }
}

fn progress_loop(c: &Counters, done: &AtomicBool, total_files: u64, total_bytes: u64) {
    let start = Instant::now();
    while !done.load(Relaxed) {
        thread::sleep(Duration::from_millis(250));
        let bytes = c.bytes_done.load(Relaxed);
        let files = c.files_copied.load(Relaxed)
            + c.files_skipped.load(Relaxed)
            + c.files_failed.load(Relaxed);
        let secs = start.elapsed().as_secs_f64().max(0.001);
        eprint!(
            "\r{files}/{total_files} files  {:.1}/{:.1} MiB  {:.1} MiB/s   ",
            mib(bytes),
            mib(total_bytes),
            mib(bytes) / secs
        );
    }
    eprintln!();
}

fn mib(bytes: u64) -> f64 {
    bytes as f64 / 1_048_576.0
}

fn print_summary(r: &Report) {
    if r.dry_run {
        println!(
            "dry run: {} files, {:.1} MiB would be copied ({} excluded, {} symlinks skipped)",
            r.files_total,
            mib(r.bytes_total),
            r.files_excluded,
            r.symlinks_skipped
        );
        return;
    }
    println!(
        "copied {} files ({:.1} MiB) in {:.2}s, {:.1} MiB/s | skipped {} | failed {} | excluded {}",
        r.files_copied,
        mib(r.bytes_copied),
        r.seconds,
        r.mib_per_s,
        r.files_skipped,
        r.files_failed,
        r.files_excluded
    );
    println!(
        "storage {:?} -> {:?}, {} parallel, verify {:?}{}",
        r.source_storage,
        r.dest_storage,
        r.threads,
        r.verify,
        if r.verify_auto { " (auto)" } else { "" }
    );
    for f in &r.failures {
        eprintln!("FAILED {}: {}", f.path, f.error);
    }
}
