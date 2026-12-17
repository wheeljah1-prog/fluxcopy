use std::{
    fs,
    path::{Path, PathBuf},
};

use fluxcopy::{engine::part_path, hash::hash_file, run_copy, Algo, Conflict, CopyOptions};
use tempfile::TempDir;

struct Fixture {
    _tmp: TempDir,
    src: PathBuf,
    dest: PathBuf,
    journals: PathBuf,
}

fn fixture() -> Fixture {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    let dest = tmp.path().join("out");
    let journals = tmp.path().join("journals");
    fs::create_dir_all(&src).unwrap();
    Fixture { src, dest, journals, _tmp: tmp }
}

impl Fixture {
    fn opts(&self) -> CopyOptions {
        CopyOptions { journal_dir: Some(self.journals.clone()), ..Default::default() }
    }
    fn write(&self, rel: &str, data: &[u8]) -> PathBuf {
        let p = self.src.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, data).unwrap();
        p
    }
    /// Where `rel` (inside src) lands: dest/src/rel.
    fn out(&self, rel: &str) -> PathBuf {
        self.dest.join("src").join(rel)
    }
    /// Pretend an earlier run of this job started `secs_ago` and never finished.
    fn unfinished_journal(&self, secs_ago: i64) {
        let now = fluxcopy::journal::unix_secs(std::time::SystemTime::now());
        let header = fluxcopy::journal::Header { started_at: now - secs_ago };
        fs::create_dir_all(&self.journals).unwrap();
        let path = fluxcopy::journal::journal_path(&self.journals, std::slice::from_ref(&self.src), &self.dest);
        fs::write(path, serde_json::to_string(&header).unwrap() + "\n").unwrap();
    }
    fn copy(&self, opts: &CopyOptions) -> fluxcopy::Report {
        run_copy(std::slice::from_ref(&self.src), &self.dest, opts).unwrap()
    }
}

/// Deterministic, non-repeating-looking bytes.
fn data(len: usize, seed: u32) -> Vec<u8> {
    let mut x = seed.wrapping_mul(2_654_435_761).wrapping_add(1);
    (0..len)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x as u8
        })
        .collect()
}

fn same(a: &Path, b: &Path) {
    assert_eq!(fs::read(a).unwrap(), fs::read(b).unwrap(), "{} != {}", a.display(), b.display());
}

#[test]
fn copies_a_tree_with_empty_files_and_folders() {
    let f = fixture();
    let a = f.write("a.txt", b"hello");
    let b = f.write("sub/deeper/b.bin", &data(3 << 20, 1));
    let e = f.write("empty.txt", b"");
    fs::create_dir_all(f.src.join("empty_dir")).unwrap();

    let r = f.copy(&f.opts());

    assert_eq!(r.files_copied, 3);
    assert!(r.failures.is_empty(), "{:?}", r.failures);
    same(&a, &f.out("a.txt"));
    same(&b, &f.out("sub/deeper/b.bin"));
    same(&e, &f.out("empty.txt"));
    assert!(f.out("empty_dir").is_dir());
    assert!(!part_path(&f.out("a.txt")).exists());
}

#[test]
fn large_file_goes_through_the_pipeline() {
    let f = fixture();
    let big = f.write("big.bin", &data(40 << 20, 2));
    let r = f.copy(&f.opts());
    assert_eq!(r.files_copied, 1);
    same(&big, &f.out("big.bin"));
}

#[test]
fn keeps_modification_time() {
    let f = fixture();
    let a = f.write("a.txt", b"x");
    let t = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_600_000_000);
    fs::OpenOptions::new()
        .write(true)
        .open(&a)
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(t))
        .unwrap();
    f.copy(&f.opts());
    assert_eq!(fs::metadata(f.out("a.txt")).unwrap().modified().unwrap(), t);
}

#[test]
fn resumes_from_a_partial_file() {
    let f = fixture();
    let src = data(12 << 20, 3);
    let path = f.write("big.bin", &src);
    let out = f.out("big.bin");
    fs::create_dir_all(out.parent().unwrap()).unwrap();
    fs::write(part_path(&out), &src[..5 << 20]).unwrap();

    let r = f.copy(&f.opts());

    assert_eq!(r.files_copied, 1);
    same(&path, &out);
}

#[test]
fn restarts_when_the_partial_file_is_wrong() {
    let f = fixture();
    let path = f.write("big.bin", &data(12 << 20, 4));
    let out = f.out("big.bin");
    fs::create_dir_all(out.parent().unwrap()).unwrap();
    fs::write(part_path(&out), vec![0u8; 5 << 20]).unwrap();

    let r = f.copy(&f.opts());

    assert!(r.failures.is_empty(), "{:?}", r.failures);
    same(&path, &out);
    assert!(!part_path(&out).exists());
}

#[test]
fn replaces_a_small_file_left_half_copied() {
    let f = fixture();
    let path = f.write("a.bin", &data(100_000, 6));
    let out = f.out("a.bin");
    fs::create_dir_all(out.parent().unwrap()).unwrap();
    // An earlier run of this job started 10 s ago and stopped mid-file.
    f.unfinished_journal(10);
    fs::write(&out, b"partial").unwrap();

    let r = f.copy(&f.opts()); // default conflict mode is skip

    assert_eq!(r.files_copied, 1);
    same(&path, &out);
}

#[test]
fn a_resumed_job_skips_files_it_already_finished() {
    let f = fixture();
    f.write("a.txt", b"1");
    f.write("b.txt", b"2");
    f.copy(&f.opts());
    f.unfinished_journal(10);

    let r = f.copy(&CopyOptions { conflict: Conflict::Overwrite, ..f.opts() });

    assert_eq!(r.files_skipped, 2);
    assert_eq!(r.files_copied, 0);
}

#[test]
fn keeps_older_destination_files_on_resume() {
    let f = fixture();
    f.write("a.txt", b"new");
    let out = f.out("a.txt");
    fs::create_dir_all(out.parent().unwrap()).unwrap();
    fs::write(&out, b"users own older file").unwrap();
    let old = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_500_000_000);
    fs::OpenOptions::new()
        .write(true)
        .open(&out)
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(old))
        .unwrap();
    f.unfinished_journal(10);

    let r = f.copy(&f.opts());

    assert_eq!(r.files_skipped, 1);
    assert_eq!(fs::read(&out).unwrap(), b"users own older file");
}

#[test]
fn conflict_modes() {
    let f = fixture();
    let a = f.write("a.txt", b"original");
    f.copy(&f.opts());
    fs::write(f.out("a.txt"), b"changed").unwrap();

    let r = f.copy(&f.opts()); // default: skip
    assert_eq!(r.files_skipped, 1);
    assert_eq!(fs::read(f.out("a.txt")).unwrap(), b"changed");

    let r = f.copy(&CopyOptions { conflict: Conflict::Overwrite, ..f.opts() });
    assert_eq!(r.files_copied, 1);
    same(&a, &f.out("a.txt"));
}

#[test]
fn excludes_by_name_and_folder() {
    let f = fixture();
    f.write("keep.txt", b"1");
    f.write("junk.tmp", b"2");
    f.write("node_modules/x.js", b"3");
    let r = f.copy(&CopyOptions {
        excludes: vec!["*.tmp".into(), "node_modules".into()],
        ..f.opts()
    });
    assert_eq!(r.files_copied, 1);
    assert_eq!(r.files_excluded, 2);
    assert!(f.out("keep.txt").exists());
    assert!(!f.out("junk.tmp").exists());
    assert!(!f.out("node_modules").exists());
}

#[test]
fn every_verify_algorithm_copies_correctly() {
    for algo in [Algo::None, Algo::Xxh3, Algo::Blake3, Algo::Sha256] {
        let f = fixture();
        let p = f.write("a.bin", &data(1 << 20, 5));
        let r = f.copy(&CopyOptions { verify: Some(algo), ..f.opts() });
        assert_eq!(r.files_copied, 1, "{algo:?}");
        same(&p, &f.out("a.bin"));
    }
}

#[test]
fn auto_verify_follows_the_destination_drive() {
    let f = fixture();
    f.write("a.txt", b"1");
    let r = f.copy(&f.opts());
    assert!(r.verify_auto);
    assert_eq!(r.verify, fluxcopy::auto_verify(r.dest_storage));
    assert_eq!(fluxcopy::auto_verify(fluxcopy::StorageKind::Ssd), Algo::None);
    assert_eq!(fluxcopy::auto_verify(fluxcopy::StorageKind::Removable), Algo::Xxh3);
    assert_eq!(fluxcopy::auto_verify(fluxcopy::StorageKind::Network), Algo::Xxh3);
}

#[test]
fn wrong_leftover_is_discarded_even_without_verification() {
    let f = fixture();
    let path = f.write("big.bin", &data(12 << 20, 7));
    let out = f.out("big.bin");
    fs::create_dir_all(out.parent().unwrap()).unwrap();
    fs::write(part_path(&out), vec![0u8; 5 << 20]).unwrap();

    let r = f.copy(&CopyOptions { verify: Some(Algo::None), ..f.opts() });

    assert!(r.failures.is_empty(), "{:?}", r.failures);
    same(&path, &out);
}

#[test]
fn cancelled_job_copies_nothing_and_keeps_its_journal() {
    let f = fixture();
    f.write("a.txt", b"1");
    let opts = f.opts();
    let plan = fluxcopy::prepare(std::slice::from_ref(&f.src), &f.dest, &opts).unwrap();
    let counters = fluxcopy::Counters::default();
    counters.cancel.store(true, std::sync::atomic::Ordering::Relaxed);

    let r = fluxcopy::execute(&plan, std::slice::from_ref(&f.src), &f.dest, &opts, &counters).unwrap();

    assert!(r.cancelled);
    assert_eq!(r.files_copied, 0);
    assert!(r.failures.is_empty());
    assert_eq!(fs::read_dir(&f.journals).unwrap().count(), 1);
}

#[test]
fn known_hash_values() {
    let f = fixture();
    let p = f.write("abc.txt", b"abc");
    assert_eq!(
        hash_file(&p, Algo::Sha256, 4096).unwrap().unwrap(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        hash_file(&p, Algo::Blake3, 4096).unwrap().unwrap(),
        "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85"
    );
    assert_eq!(hash_file(&p, Algo::None, 4096).unwrap(), None);
}

#[test]
fn refuses_to_copy_a_folder_into_itself() {
    let f = fixture();
    f.write("a.txt", b"1");
    let inside = f.src.join("backup");
    assert!(run_copy(std::slice::from_ref(&f.src), &inside, &f.opts()).is_err());
}

#[test]
fn refuses_two_sources_with_the_same_name() {
    let f = fixture();
    let a = f.write("one/x.bin", b"first");
    let b = f.write("two/X.bin", b"second");
    assert!(run_copy(&[a, b], &f.dest, &f.opts()).is_err());
    assert!(!f.dest.join("x.bin").exists());
}

#[test]
fn overwrite_keeps_the_old_small_file_when_the_copy_fails() {
    let f = fixture();
    let path = f.write("a.txt", b"new");
    let out = f.dest.join("a.txt");
    fs::create_dir_all(&f.dest).unwrap();
    fs::write(&out, b"old").unwrap();
    // Hold the source open without sharing so every copy attempt fails.
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        let _lock = fs::OpenOptions::new().read(true).share_mode(0).open(&path).unwrap();
        let mut opts = f.opts();
        opts.conflict = Conflict::Overwrite;
        opts.retries = 0;
        let r = run_copy(std::slice::from_ref(&path), &f.dest, &opts).unwrap();
        assert_eq!(r.files_failed, 1);
        assert_eq!(fs::read(&out).unwrap(), b"old");
        assert!(!fluxcopy::engine::part_path(&out).exists());
    }
    let mut opts = f.opts();
    opts.conflict = Conflict::Overwrite;
    run_copy(std::slice::from_ref(&path), &f.dest, &opts).unwrap();
    assert_eq!(fs::read(&out).unwrap(), b"new");
}

#[test]
fn an_old_unfinished_job_does_not_replace_files_edited_since() {
    let f = fixture();
    f.write("a.txt", b"source");
    let out = f.out("a.txt");
    fs::create_dir_all(out.parent().unwrap()).unwrap();
    // Journal from a run that started 2 h ago and last wrote 1 h ago ...
    f.unfinished_journal(7200);
    let journal = fluxcopy::journal::journal_path(&f.journals, std::slice::from_ref(&f.src), &f.dest);
    let hour_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    fs::OpenOptions::new()
        .write(true)
        .open(&journal)
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(hour_ago))
        .unwrap();
    // ... and a destination file the user edited just now.
    fs::write(&out, b"user edit").unwrap();

    f.copy(&f.opts()); // skip mode
    assert_eq!(fs::read(&out).unwrap(), b"user edit");
}

#[test]
fn starting_over_still_replaces_leftovers_of_the_stopped_run() {
    let f = fixture();
    let path = f.write("a.txt", b"the full source");
    let out = f.out("a.txt");
    fs::create_dir_all(out.parent().unwrap()).unwrap();
    f.unfinished_journal(10);
    fs::write(&out, b"the fu").unwrap(); // cut short by the crash
    let mut opts = f.opts();
    opts.resume = false; // "start over" (CLI --fresh)
    f.copy(&opts);
    same(&path, &out);
}

#[test]
fn files_edited_between_two_stopped_runs_are_kept() {
    let f = fixture();
    let a = f.write("a.txt", b"source a");
    f.write("b.txt", b"source b");
    let (out_a, out_b) = (f.out("a.txt"), f.out("b.txt"));
    fs::create_dir_all(out_a.parent().unwrap()).unwrap();
    let now = fluxcopy::journal::unix_secs(std::time::SystemTime::now());
    let ago = |s: u64| std::time::SystemTime::now() - std::time::Duration::from_secs(s);
    // Run 1: 3 h to 2.5 h ago. Run 2 started 10 min ago and stopped.
    fs::create_dir_all(&f.journals).unwrap();
    let journal = fluxcopy::journal::journal_path(&f.journals, std::slice::from_ref(&f.src), &f.dest);
    let lines = [
        format!("{{\"started_at\":{}}}", now - 3 * 3600),
        format!("{{\"alive\":{}}}", now - 9000),
        format!("{{\"run_started\":{}}}", now - 600),
    ];
    fs::write(&journal, lines.join("\n") + "\n").unwrap();
    let set_mtime = |p: &Path, t| {
        fs::OpenOptions::new().write(true).open(p).unwrap()
            .set_times(fs::FileTimes::new().set_modified(t)).unwrap();
    };
    // a: half-written by run 1. b: edited by the user 1 h ago, between the runs.
    fs::write(&out_a, b"sou").unwrap();
    set_mtime(&out_a, ago(9100));
    fs::write(&out_b, b"user edit").unwrap();
    set_mtime(&out_b, ago(3600));

    f.copy(&f.opts()); // skip mode
    same(&a, &out_a);
    assert_eq!(fs::read(&out_b).unwrap(), b"user edit");
}

#[test]
fn verifying_from_disk_matches_a_normal_read() {
    let dir = tempfile::tempdir().unwrap();
    for (i, len) in [0usize, 1, 4095, 4097, (5 << 20) + 3].into_iter().enumerate() {
        let p = dir.path().join(format!("f{i}"));
        fs::write(&p, data(len, i as u32)).unwrap();
        for algo in [Algo::Xxh3, Algo::Blake3, Algo::Sha256] {
            assert_eq!(
                fluxcopy::hash::hash_file_from_disk(&p, algo, 1 << 20).unwrap(),
                fluxcopy::hash::hash_file(&p, algo, 1 << 20).unwrap(),
                "len {len} {algo:?}"
            );
        }
    }
}

#[test]
fn refuses_to_paste_into_the_folder_it_came_from() {
    let f = fixture();
    f.write("a.txt", b"keep me");
    let file = f.src.join("a.txt");
    let mut opts = f.opts();
    opts.conflict = Conflict::Overwrite;
    assert!(run_copy(std::slice::from_ref(&file), &f.src, &opts).is_err());
    assert!(run_copy(std::slice::from_ref(&f.src), f.src.parent().unwrap(), &opts).is_err());
    assert_eq!(fs::read(&file).unwrap(), b"keep me");
}

#[test]
fn journal_is_removed_after_success() {
    let f = fixture();
    f.write("a.txt", b"1");
    f.copy(&f.opts());
    let left = fs::read_dir(&f.journals).map(|d| d.count()).unwrap_or(0);
    assert_eq!(left, 0);
}
