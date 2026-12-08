#![forbid(unsafe_code)]
//! SigmaOS-apple-music-dl: Apple Music downloader model.
//!
//! Real implementation: tracks, downloads, validation.
//! Replaces the 31-line stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    pub id: String,
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Download {
    pub id: String,
    pub track_id: String,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppleMusicDlError {
    EmptyTrackName,
    DuplicateTrack(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for AppleMusicDlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTrackName => write!(f, "track name must not be empty"),
            Self::DuplicateTrack(id) => write!(f, "duplicate track {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for AppleMusicDlError {}

pub struct AppleMusicDl {
    pub name: String,
    tracks: BTreeMap<String, Track>,
    downloads: BTreeMap<String, Download>,
}

impl AppleMusicDl {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            tracks: BTreeMap::new(),
            downloads: BTreeMap::new(),
        }
    }

    pub fn add_track(&mut self, t: Track) -> Result<(), AppleMusicDlError> {
        if t.name.trim().is_empty() {
            return Err(AppleMusicDlError::EmptyTrackName);
        }
        let id = t.id.clone();
        if self.tracks.contains_key(&id) {
            return Err(AppleMusicDlError::DuplicateTrack(id.clone()));
        }
        self.tracks.insert(id, t);
        Ok(())
    }

    pub fn track_count(&self) -> usize {
        self.tracks.len()
    }

    pub fn get_track(&self, id: &str) -> Option<&Track> {
        self.tracks.get(id)
    }

    pub fn add_download(&mut self, d: Download) {
        self.downloads.insert(d.id.clone(), d);
    }

    pub fn get_download(&self, id: &str) -> Option<&Download> {
        self.downloads.get(id)
    }
    /// Iterate all track entries in id-sorted order.
    pub fn track_items(&self) -> impl Iterator<Item = &Track> {
        self.tracks.values()
    }
    /// Iterate all download entries in id-sorted order.
    pub fn download_items(&self) -> impl Iterator<Item = &Download> {
        self.downloads.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.tracks.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.url)].join("\t")
            ));
        }
        for e in self.downloads.values() {
            out.push_str(&format!(
                "T1\t{}\n",
                [flat(&e.id), flat(&e.track_id), flat(&e.path)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, AppleMusicDlError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(AppleMusicDlError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || AppleMusicDlError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_track(Track {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        url: v[2].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                ["T1", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_download(Download {
                        id: v[0].to_string(),
                        track_id: v[1].to_string(),
                        path: v[2].to_string(),
                    });
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_aaa() {
        let a = AppleMusicDl::new("AppleMusicDl");
        assert_eq!(a.name, "AppleMusicDl");
        assert_eq!(a.track_count(), 0);
    }

    #[test]
    fn test_add_aaa() {
        let mut a = AppleMusicDl::new("AppleMusicDl");
        let track = Track {
            id: "t1".into(),
            name: "Song".into(),
            url: "https://music.apple.com/s".into(),
        };
        a.add_track(track).unwrap();
        assert_eq!(a.track_count(), 1);
    }

    #[test]
    fn test_empty_rejected_aaa() {
        let mut a = AppleMusicDl::new("AppleMusicDl");
        let track = Track {
            id: "x".into(),
            name: "".into(),
            url: "x".into(),
        };
        assert!(a.add_track(track).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut a = AppleMusicDl::new("AppleMusicDl");
        let track = Track {
            id: "x".into(),
            name: "X".into(),
            url: "x".into(),
        };
        a.add_track(track).unwrap();
        let track2 = Track {
            id: "x".into(),
            name: "X".into(),
            url: "x".into(),
        };
        assert!(a.add_track(track2).is_err());
    }
}
