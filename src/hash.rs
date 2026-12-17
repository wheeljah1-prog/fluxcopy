//! Hash algorithms used to verify copies.

use std::{fs::File, io::Read, path::Path};

use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use sha2::Digest;

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Algo {
    /// No verification
    None,
    /// xxHash3-128: fastest, detects accidental corruption
    Xxh3,
    /// BLAKE3: fast cryptographic hash
    Blake3,
    /// SHA-256: slowest, widely recognised
    Sha256,
}

/// A running hash over a stream of bytes.
pub enum Hasher {
    Xxh3(Box<xxhash_rust::xxh3::Xxh3>),
    Blake3(Box<blake3::Hasher>),
    Sha256(sha2::Sha256),
}

impl Hasher {
    /// Returns `None` for [`Algo::None`].
    pub fn new(algo: Algo) -> Option<Self> {
        match algo {
            Algo::None => None,
            Algo::Xxh3 => Some(Self::Xxh3(Box::new(xxhash_rust::xxh3::Xxh3::new()))),
            Algo::Blake3 => Some(Self::Blake3(Box::new(blake3::Hasher::new()))),
            Algo::Sha256 => Some(Self::Sha256(sha2::Sha256::new())),
        }
    }

    pub fn update(&mut self, data: &[u8]) {
        match self {
            Self::Xxh3(h) => h.update(data),
            Self::Blake3(h) => {
                h.update(data);
            }
            Self::Sha256(h) => Digest::update(h, data),
        }
    }

    /// Lowercase hex digest.
    pub fn finish(self) -> String {
        match self {
            Self::Xxh3(h) => format!("{:032x}", h.digest128()),
            Self::Blake3(h) => h.finalize().to_hex().to_string(),
            Self::Sha256(h) => hex::encode(Digest::finalize(h)),
        }
    }
}

/// Hash a whole file. Returns `Ok(None)` for [`Algo::None`].
pub fn hash_file(path: &Path, algo: Algo, buf_size: usize) -> std::io::Result<Option<String>> {
    let Some(mut hasher) = Hasher::new(algo) else {
        return Ok(None);
    };
    let mut file = File::open(path)?;
    let mut buf = vec![0u8; buf_size.max(4096)];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(Some(hasher.finish()))
}

/// Hash a copy just written, reading it from the drive rather than from the
/// Windows file cache. A plain read right after writing is served from memory,
/// so it would miss data that reached the drive damaged (say a bad USB stick).
/// Windows writes a file's cached changes out before such a read.
/// Falls back to a normal read where the drive does not allow unbuffered reads
/// (some network shares).
pub fn hash_file_from_disk(path: &Path, algo: Algo, buf_size: usize) -> std::io::Result<Option<String>> {
    #[cfg(windows)]
    {
        if algo == Algo::None {
            return Ok(None);
        }
        match unbuffered::hash(path, algo, buf_size) {
            Ok(h) => return Ok(Some(h)),
            Err(e) if e.raw_os_error() == Some(87) => {} // ERROR_INVALID_PARAMETER
            Err(e) => return Err(e),
        }
    }
    hash_file(path, algo, buf_size)
}

#[cfg(windows)]
mod unbuffered {
    use std::{
        alloc::{alloc_zeroed, dealloc, Layout},
        fs::OpenOptions,
        io::Read,
        os::windows::fs::OpenOptionsExt,
        path::Path,
    };

    use windows_sys::Win32::Storage::FileSystem::{FILE_FLAG_NO_BUFFERING, FILE_FLAG_SEQUENTIAL_SCAN};

    use super::{Algo, Hasher};

    /// Unbuffered reads need a buffer aligned to, and sized in multiples of,
    /// the drive's sector size; 4096 covers every common drive.
    const ALIGN: usize = 4096;

    struct AlignedBuf {
        ptr: *mut u8,
        layout: Layout,
    }

    impl AlignedBuf {
        fn new(len: usize) -> Self {
            let layout = Layout::from_size_align(len, ALIGN).expect("valid layout");
            // SAFETY: the layout has a non-zero size.
            let ptr = unsafe { alloc_zeroed(layout) };
            assert!(!ptr.is_null(), "out of memory");
            Self { ptr, layout }
        }
        fn as_mut(&mut self) -> &mut [u8] {
            // SAFETY: ptr points to layout.size() initialised bytes owned by self.
            unsafe { std::slice::from_raw_parts_mut(self.ptr, self.layout.size()) }
        }
    }

    impl Drop for AlignedBuf {
        fn drop(&mut self) {
            // SAFETY: allocated in `new` with this layout.
            unsafe { dealloc(self.ptr, self.layout) }
        }
    }

    pub fn hash(path: &Path, algo: Algo, buf_size: usize) -> std::io::Result<String> {
        let mut hasher = Hasher::new(algo).expect("not Algo::None");
        let mut file = OpenOptions::new()
            .read(true)
            .custom_flags(FILE_FLAG_NO_BUFFERING | FILE_FLAG_SEQUENTIAL_SCAN)
            .open(path)?;
        let len = buf_size.max(ALIGN).div_ceil(ALIGN) * ALIGN;
        let mut buf = AlignedBuf::new(len);
        let buf = buf.as_mut();
        loop {
            // Reads stay sector-sized; the last one returns the short tail.
            let n = file.read(buf)?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
        }
        Ok(hasher.finish())
    }
}
