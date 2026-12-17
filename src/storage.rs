//! Detect what kind of storage a path lives on, to pick how many files to copy at once.

use std::path::Path;

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum StorageKind {
    Ssd,
    Hdd,
    Removable,
    Network,
    Unknown,
}

impl StorageKind {
    /// How many files to copy at the same time on this kind of storage.
    /// Spinning disks get one ordered stream; SSDs get many parallel files.
    pub fn default_parallelism(self) -> usize {
        let cpus = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
        match self {
            StorageKind::Ssd => cpus.clamp(8, 16),
            StorageKind::Hdd => 1,
            StorageKind::Removable => 2,
            StorageKind::Network => 8,
            StorageKind::Unknown => 4,
        }
    }
}

/// Best-effort detection; returns [`StorageKind::Unknown`] when unsure.
pub fn detect(path: &Path) -> StorageKind {
    imp::detect(path)
}

#[cfg(not(windows))]
mod imp {
    use super::StorageKind;
    use std::path::Path;

    pub fn detect(_path: &Path) -> StorageKind {
        StorageKind::Unknown
    }
}

#[cfg(windows)]
mod imp {
    use super::StorageKind;
    use std::{ffi::OsStr, mem::size_of, os::windows::ffi::OsStrExt, path::Path};
    use windows_sys::Win32::{
        Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
        Storage::FileSystem::{
            CreateFileW, GetDriveTypeW, GetVolumePathNameW, FILE_SHARE_READ, FILE_SHARE_WRITE,
            OPEN_EXISTING,
        },
        System::{
            Ioctl::{
                PropertyStandardQuery, StorageDeviceSeekPenaltyProperty,
                DEVICE_SEEK_PENALTY_DESCRIPTOR, IOCTL_STORAGE_QUERY_PROPERTY,
                STORAGE_PROPERTY_QUERY,
            },
            IO::DeviceIoControl,
        },
    };

    const DRIVE_REMOVABLE: u32 = 2;
    const DRIVE_FIXED: u32 = 3;
    const DRIVE_REMOTE: u32 = 4;
    const DRIVE_CDROM: u32 = 5;

    fn wide(s: &OsStr) -> Vec<u16> {
        s.encode_wide().chain(std::iter::once(0)).collect()
    }

    pub fn detect(path: &Path) -> StorageKind {
        // The destination may not exist yet: walk up to an existing ancestor.
        let mut p = path.to_path_buf();
        while !p.exists() {
            if !p.pop() {
                return StorageKind::Unknown;
            }
        }
        let p = std::fs::canonicalize(&p).unwrap_or(p);
        let wp = wide(p.as_os_str());
        let mut vol = [0u16; 512];
        // SAFETY: both buffers are valid and NUL-terminated / sized as passed.
        if unsafe { GetVolumePathNameW(wp.as_ptr(), vol.as_mut_ptr(), vol.len() as u32) } == 0 {
            return StorageKind::Unknown;
        }
        // SAFETY: `vol` holds a NUL-terminated volume path written above.
        match unsafe { GetDriveTypeW(vol.as_ptr()) } {
            DRIVE_REMOTE => return StorageKind::Network,
            DRIVE_REMOVABLE | DRIVE_CDROM => return StorageKind::Removable,
            DRIVE_FIXED => {}
            _ => return StorageKind::Unknown,
        }

        // "\\?\C:\" or "C:\" -> "C:"
        let len = vol.iter().position(|&c| c == 0).unwrap_or(0);
        let root = String::from_utf16_lossy(&vol[..len]);
        let letter = root.trim_start_matches(r"\\?\").trim_end_matches('\\');
        if letter.len() != 2 || !letter.ends_with(':') {
            return StorageKind::Unknown; // mounted folder or other layout
        }

        let device = wide(OsStr::new(&format!(r"\\.\{letter}")));
        // SAFETY: valid NUL-terminated path; zero access rights is enough for this query.
        let handle = unsafe {
            CreateFileW(
                device.as_ptr(),
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return StorageKind::Unknown;
        }
        let query = STORAGE_PROPERTY_QUERY {
            PropertyId: StorageDeviceSeekPenaltyProperty,
            QueryType: PropertyStandardQuery,
            AdditionalParameters: [0],
        };
        // SAFETY: plain-old-data struct, all-zero is a valid value.
        let mut desc: DEVICE_SEEK_PENALTY_DESCRIPTOR = unsafe { std::mem::zeroed() };
        let mut returned = 0u32;
        // SAFETY: buffers point to live locals with the sizes passed.
        let ok = unsafe {
            DeviceIoControl(
                handle,
                IOCTL_STORAGE_QUERY_PROPERTY,
                &query as *const _ as *const _,
                size_of::<STORAGE_PROPERTY_QUERY>() as u32,
                &mut desc as *mut _ as *mut _,
                size_of::<DEVICE_SEEK_PENALTY_DESCRIPTOR>() as u32,
                &mut returned,
                std::ptr::null_mut(),
            )
        };
        // SAFETY: handle was returned by CreateFileW and is closed once.
        unsafe { CloseHandle(handle) };
        if ok == 0 {
            return StorageKind::Unknown;
        }
        if desc.IncursSeekPenalty != 0 {
            StorageKind::Hdd
        } else {
            StorageKind::Ssd
        }
    }
}
