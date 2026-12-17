//! Turn source paths into a list of files and folders to create.

use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{bail, Context, Result};
use globset::GlobSet;
use walkdir::WalkDir;

pub struct FileJob {
    pub src: PathBuf,
    pub dst: PathBuf,
    /// Path relative to the destination folder; also the journal key.
    pub rel: PathBuf,
    pub size: u64,
}

#[derive(Default)]
pub struct Plan {
    pub files: Vec<FileJob>,
    /// Folders to create, parents first (empty folders included).
    pub dirs: Vec<PathBuf>,
    pub total_bytes: u64,
    pub excluded: usize,
    pub symlinks_skipped: usize,
}

/// Each source is placed inside `dest` under its own name, like `cp -r a b dest/`.
pub fn build(sources: &[PathBuf], dest: &Path, excludes: &GlobSet) -> Result<Plan> {
    let mut plan = Plan::default();
    plan.dirs.push(dest.to_path_buf());

    for src in sources {
        let meta = fs::symlink_metadata(src)
            .with_context(|| format!("cannot read source {}", src.display()))?;
        let name = src
            .file_name()
            .map(PathBuf::from)
            .with_context(|| format!("copying a drive root is not supported yet: {}", src.display()))?;

        if meta.file_type().is_symlink() {
            plan.symlinks_skipped += 1;
            continue;
        }
        reject_same_place(src, dest)?;
        if meta.is_file() {
            if is_excluded(excludes, &name) {
                plan.excluded += 1;
                continue;
            }
            plan.total_bytes += meta.len();
            plan.files.push(FileJob {
                src: src.clone(),
                dst: dest.join(&name),
                rel: name,
                size: meta.len(),
            });
            continue;
        }
        if !meta.is_dir() {
            continue;
        }
        reject_dest_inside(src, dest)?;

        let mut walker = WalkDir::new(src).follow_links(false).sort_by_file_name().into_iter();
        while let Some(entry) = walker.next() {
            let entry = entry?;
            let rel = name.join(entry.path().strip_prefix(src)?);
            let ft = entry.file_type();
            if entry.depth() > 0 && is_excluded(excludes, &rel) {
                plan.excluded += 1;
                if ft.is_dir() {
                    walker.skip_current_dir();
                }
                continue;
            }
            if ft.is_symlink() {
                plan.symlinks_skipped += 1;
            } else if ft.is_dir() {
                plan.dirs.push(dest.join(&rel));
            } else if ft.is_file() {
                let size = entry.metadata()?.len();
                plan.total_bytes += size;
                plan.files.push(FileJob {
                    src: entry.path().to_path_buf(),
                    dst: dest.join(&rel),
                    rel,
                    size,
                });
            }
        }
    }
    reject_duplicate_targets(&plan)?;
    Ok(plan)
}

/// Two sources with the same name (say `C:\a\x.bin` and `D:\b\x.bin`) would
/// both be written to `dest\x.bin` at once. Windows names ignore case.
fn reject_duplicate_targets(plan: &Plan) -> Result<()> {
    let mut seen = std::collections::HashMap::new();
    for job in &plan.files {
        let key = job.dst.to_string_lossy().to_lowercase();
        if let Some(first) = seen.insert(key, &job.src) {
            bail!(
                "{} and {} would both be copied to {}: copy them separately",
                first.display(),
                job.src.display(),
                job.dst.display()
            );
        }
    }
    Ok(())
}

/// A glob matches either the whole relative path or just the file name.
fn is_excluded(set: &GlobSet, rel: &Path) -> bool {
    !set.is_empty() && (set.is_match(rel) || rel.file_name().is_some_and(|n| set.is_match(n)))
}

/// Copying an item into the folder it already lives in would copy each file
/// onto itself (and "overwrite" would truncate it).
fn reject_same_place(src: &Path, dest: &Path) -> Result<()> {
    let (Some(parent), Ok(real_dest)) = (src.parent(), fs::canonicalize(dest)) else {
        return Ok(()); // destination not created yet: cannot be the same folder
    };
    if fs::canonicalize(parent).is_ok_and(|p| p == real_dest) {
        bail!(
            "{} is already in {}: choose another destination",
            src.display(),
            dest.display()
        );
    }
    Ok(())
}

/// Copying a folder into itself would never finish growing.
fn reject_dest_inside(src: &Path, dest: &Path) -> Result<()> {
    let shown = src;
    let src = fs::canonicalize(src)?;
    let mut probe = dest.to_path_buf();
    let mut tail = Vec::new();
    while !probe.exists() {
        match (probe.file_name().map(|n| n.to_os_string()), probe.parent()) {
            (Some(n), Some(parent)) => {
                tail.push(n);
                probe = parent.to_path_buf();
            }
            _ => return Ok(()),
        }
    }
    let mut full = fs::canonicalize(&probe)?;
    for part in tail.iter().rev() {
        full.push(part);
    }
    if full.starts_with(&src) {
        bail!(
            "destination {} is inside source {}",
            dest.display(),
            shown.display()
        );
    }
    Ok(())
}
