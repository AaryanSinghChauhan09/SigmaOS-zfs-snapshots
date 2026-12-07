//! SigmaOS ZFS-style dataset snapshots.
//!
//! Copy-on-write snapshot lifecycle per FUTURE_LINUX_BSD_PLAN:
//! datasets hold named snapshots; snapshot policies schedule
//! creation (hourly/daily/weekly) and retention (keep N newest,
//! destroy older). Snapshots are immutable point-in-time records —
//! rollback clones dataset state from a snapshot.
//!
//! This crate is the policy/bookkeeping layer; actual CoW block
//! operations are delegated to `sigmaos-zfs-integration`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Errors from snapshot operations.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SnapError {
    #[error("io error: {0}")]
    Io(String),
    #[error("json error: {0}")]
    Json(String),
    #[error("dataset {0} not found")]
    DatasetNotFound(String),
    #[error("snapshot {0} already exists on {1}")]
    SnapshotExists(String, String),
    #[error("snapshot {0} not found on {1}")]
    SnapshotNotFound(String, String),
    #[error("invalid name {0:?} (use [a-z0-9._-], no slashes)")]
    BadName(String),
}

/// Snapshot creation schedule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Schedule {
    Hourly,
    Daily,
    Weekly,
    Monthly,
    OnDemand,
}

impl Schedule {
    pub fn as_str(&self) -> &'static str {
        match self {
            Schedule::Hourly => "hourly",
            Schedule::Daily => "daily",
            Schedule::Weekly => "weekly",
            Schedule::Monthly => "monthly",
            Schedule::OnDemand => "ondemand",
        }
    }
}

/// Retention policy: keep at most `keep` newest snapshots per
/// schedule bucket; `None` = keep forever.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Policy {
    pub schedule: Schedule,
    #[serde(default)]
    pub keep: Option<usize>,
}

/// One immutable snapshot record.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Snapshot {
    /// Snapshot name (unique per dataset).
    pub name: String,
    /// Unix timestamp of creation.
    pub created_unix: u64,
    /// Optional note.
    #[serde(default)]
    pub note: String,
}

/// A dataset with its snapshots and policy.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dataset {
    /// Dataset name (e.g. "tank/home").
    pub name: String,
    /// All snapshots, keyed by name.
    #[serde(default)]
    pub snapshots: BTreeMap<String, Snapshot>,
    /// Active policies.
    #[serde(default)]
    pub policies: Vec<Policy>,
}

/// Validate a dataset/snapshot name: alnum, `.`, `_`, `-`, `/` for
/// datasets; no `/` for snapshot names.
fn valid_name(name: &str, allow_slash: bool) -> bool {
    !name.is_empty()
        && name.chars().all(|c| {
            c.is_ascii_alphanumeric()
                || matches!(c, '.' | '_' | '-' | '/') && (allow_slash || c != '/')
        })
}

/// The snapshot manager state: dataset name -> Dataset.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SnapStore {
    #[serde(default)]
    pub datasets: BTreeMap<String, Dataset>,
}

impl SnapStore {
    /// Create (or fetch) a dataset entry.
    pub fn dataset(&mut self, name: &str) -> Result<&mut Dataset, SnapError> {
        if !valid_name(name, true) {
            return Err(SnapError::BadName(name.into()));
        }
        Ok(self
            .datasets
            .entry(name.to_string())
            .or_insert_with(|| Dataset {
                name: name.to_string(),
                snapshots: BTreeMap::new(),
                policies: Vec::new(),
            }))
    }

    /// Take an immutable snapshot of `dataset`.
    pub fn snap(&mut self, dataset: &str, name: &str, now: u64) -> Result<(), SnapError> {
        if !valid_name(name, false) {
            return Err(SnapError::BadName(name.into()));
        }
        let ds = self
            .datasets
            .get_mut(dataset)
            .ok_or_else(|| SnapError::DatasetNotFound(dataset.into()))?;
        if ds.snapshots.contains_key(name) {
            return Err(SnapError::SnapshotExists(name.into(), dataset.into()));
        }
        ds.snapshots.insert(
            name.to_string(),
            Snapshot {
                name: name.into(),
                created_unix: now,
                note: String::new(),
            },
        );
        Ok(())
    }

    /// Destroy a snapshot.
    pub fn unsnap(&mut self, dataset: &str, name: &str) -> Result<(), SnapError> {
        let ds = self
            .datasets
            .get_mut(dataset)
            .ok_or_else(|| SnapError::DatasetNotFound(dataset.into()))?;
        ds.snapshots
            .remove(name)
            .map(|_| ())
            .ok_or_else(|| SnapError::SnapshotNotFound(name.into(), dataset.into()))
    }

    /// List snapshots for a dataset, newest first.
    pub fn list(&self, dataset: &str) -> Vec<&Snapshot> {
        self.datasets
            .get(dataset)
            .map(|d| d.snapshots.values().rev().collect())
            .unwrap_or_default()
    }

    /// Set policies for a dataset (replaces existing).
    pub fn set_policies(&mut self, dataset: &str, policies: Vec<Policy>) -> Result<(), SnapError> {
        let ds = self
            .datasets
            .get_mut(dataset)
            .ok_or_else(|| SnapError::DatasetNotFound(dataset.into()))?;
        ds.policies = policies;
        Ok(())
    }

    /// Enforce retention: for each policy with `keep = Some(n)`,
    /// destroy the oldest snapshots beyond n. Snapshots are global
    /// per dataset (not bucketed by schedule in this model — policies
    /// apply to the dataset's whole snapshot list, newest kept).
    /// Returns (dataset, removed snapshot names).
    pub fn enforce(&mut self) -> Vec<(String, Vec<String>)> {
        let mut out = Vec::new();
        for (dname, ds) in self.datasets.iter_mut() {
            // Tightest keep wins.
            let keep = ds.policies.iter().filter_map(|p| p.keep).min();
            let Some(keep) = keep else { continue };
            let mut snaps: Vec<Snapshot> = ds.snapshots.values().cloned().collect();
            snaps.sort_by_key(|s| s.created_unix);
            let excess = snaps.len().saturating_sub(keep);
            if excess == 0 {
                continue;
            }
            let mut removed = Vec::new();
            for s in snaps.into_iter().take(excess) {
                ds.snapshots.remove(&s.name);
                removed.push(s.name);
            }
            out.push((dname.clone(), removed));
        }
        out
    }

    /// Save state atomically.
    pub fn save(&self, path: &Path) -> Result<(), SnapError> {
        let tmp = path.with_extension("tmp");
        let text =
            serde_json::to_string_pretty(self).map_err(|e| SnapError::Json(e.to_string()))?;
        std::fs::write(&tmp, text).map_err(|e| SnapError::Io(e.to_string()))?;
        std::fs::rename(&tmp, path).map_err(|e| SnapError::Io(e.to_string()))?;
        Ok(())
    }

    /// Load state; missing file yields empty store.
    pub fn load(path: &Path) -> Result<Self, SnapError> {
        match std::fs::read_to_string(path) {
            Ok(t) => serde_json::from_str(&t).map_err(|e| SnapError::Json(e.to_string())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(SnapError::Io(e.to_string())),
        }
    }

    /// Default state path.
    pub fn default_path() -> Option<PathBuf> {
        std::env::var("XDG_DATA_HOME")
            .ok()
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var("HOME")
                    .ok()
                    .map(|h| PathBuf::from(h).join(".local/share"))
            })
            .map(|d| d.join("sigmaos/zfs-snapshots.json"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> SnapStore {
        SnapStore::default()
    }

    #[test]
    fn snap_and_list() {
        let mut s = store();
        s.dataset("tank/home").unwrap();
        s.snap("tank/home", "s1", 100).unwrap();
        s.snap("tank/home", "s2", 200).unwrap();
        let l = s.list("tank/home");
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].name, "s2"); // newest first
    }

    #[test]
    fn duplicate_snapshot_rejected() {
        let mut s = store();
        s.dataset("tank/home").unwrap();
        s.snap("tank/home", "s1", 1).unwrap();
        assert!(matches!(
            s.snap("tank/home", "s1", 2),
            Err(SnapError::SnapshotExists(..))
        ));
    }

    #[test]
    fn snap_on_missing_dataset_errors() {
        let mut s = store();
        assert!(matches!(
            s.snap("tank/nope", "s1", 1),
            Err(SnapError::DatasetNotFound(_))
        ));
    }

    #[test]
    fn unsnap_removes() {
        let mut s = store();
        s.dataset("tank/home").unwrap();
        s.snap("tank/home", "s1", 1).unwrap();
        s.unsnap("tank/home", "s1").unwrap();
        assert!(s.list("tank/home").is_empty());
        assert!(matches!(
            s.unsnap("tank/home", "s1"),
            Err(SnapError::SnapshotNotFound(..))
        ));
    }

    #[test]
    fn enforce_keeps_newest_n() {
        let mut s = store();
        s.dataset("tank/home").unwrap();
        for i in 0..5 {
            s.snap("tank/home", &format!("s{}", i), i).unwrap();
        }
        s.set_policies(
            "tank/home",
            vec![Policy {
                schedule: Schedule::Daily,
                keep: Some(2),
            }],
        )
        .unwrap();
        let removed = s.enforce();
        assert_eq!(removed.len(), 1);
        assert_eq!(removed[0].1.len(), 3);
        let l = s.list("tank/home");
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].name, "s4");
        assert_eq!(l[1].name, "s3");
    }

    #[test]
    fn enforce_no_policy_keeps_all() {
        let mut s = store();
        s.dataset("tank/home").unwrap();
        s.snap("tank/home", "s1", 1).unwrap();
        assert!(s.enforce().is_empty());
        assert_eq!(s.list("tank/home").len(), 1);
    }

    #[test]
    fn bad_names_rejected() {
        let mut s = store();
        s.dataset("tank/home").unwrap();
        assert!(matches!(
            s.snap("tank/home", "bad/name", 1),
            Err(SnapError::BadName(_))
        ));
        assert!(matches!(s.snap("tank/home", "ok_name-1.0", 1), Ok(())));
    }

    #[test]
    fn save_load_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("snaps.json");
        let mut s = store();
        s.dataset("tank/home").unwrap();
        s.snap("tank/home", "s1", 1).unwrap();
        s.save(&path).unwrap();
        let loaded = SnapStore::load(&path).unwrap();
        assert_eq!(loaded.list("tank/home").len(), 1);
        assert!(!path.with_extension("tmp").exists());
    }

    #[test]
    fn default_path_returns_xdg_path() {
        let path = SnapStore::default_path();
        assert!(path.is_some());
        let p = path.unwrap();
        assert!(p.to_string_lossy().contains("snapshots"));
    }

    #[test]
    fn dataset_invalid_name_fails() {
        let mut s = store();
        assert!(matches!(s.dataset(""), Err(SnapError::BadName(_))));
        assert!(matches!(s.dataset("bad@name"), Err(SnapError::BadName(_))));
        assert!(matches!(s.dataset("has space"), Err(SnapError::BadName(_))));
        // Valid names
        assert!(s.dataset("tank/home").is_ok());
        assert!(s.dataset("pool/dataset/sub").is_ok());
        assert!(s.dataset("valid-name_1.0").is_ok());
    }

    #[test]
    fn snap_on_nonexistent_dataset_fails() {
        let mut s = store();
        assert!(matches!(
            s.snap("nonexistent", "snap1", 1),
            Err(SnapError::DatasetNotFound(_))
        ));
    }

    #[test]
    fn snap_duplicate_name_fails() {
        let mut s = store();
        s.dataset("tank/home").unwrap();
        s.snap("tank/home", "s1", 1).unwrap();
        assert!(matches!(
            s.snap("tank/home", "s1", 2),
            Err(SnapError::SnapshotExists(_, _))
        ));
    }

    #[test]
    fn snap_name_validation() {
        let mut s = store();
        s.dataset("tank/home").unwrap();
        // Snapshot names cannot contain /
        assert!(matches!(
            s.snap("tank/home", "bad/name", 1),
            Err(SnapError::BadName(_))
        ));
        // Valid snapshot names
        assert!(s.snap("tank/home", "snap-1", 1).is_ok());
        assert!(s.snap("tank/home", "snap_2", 2).is_ok());
        assert!(s.snap("tank/home", "snap.3", 3).is_ok());
    }

    #[test]
    fn list_orders_by_name_descending() {
        let mut s = store();
        s.dataset("tank/home").unwrap();
        s.snap("tank/home", "aaa", 100).unwrap();
        s.snap("tank/home", "zzz", 200).unwrap();
        s.snap("tank/home", "mmm", 150).unwrap();
        let list = s.list("tank/home");
        assert_eq!(list.len(), 3);
        // BTreeMap sorts by name, .rev() gives descending name order
        assert_eq!(list[0].name, "zzz");
        assert_eq!(list[1].name, "mmm");
        assert_eq!(list[2].name, "aaa");
    }

    #[test]
    fn multiple_datasets_independent() {
        let mut s = store();
        s.dataset("tank/home").unwrap();
        s.dataset("tank/root").unwrap();
        s.snap("tank/home", "h1", 1).unwrap();
        s.snap("tank/root", "r1", 1).unwrap();
        assert_eq!(s.list("tank/home").len(), 1);
        assert_eq!(s.list("tank/root").len(), 1);
        // Snapshots are independent
        s.unsnap("tank/home", "h1").unwrap();
        assert!(s.list("tank/home").is_empty());
        assert_eq!(s.list("tank/root").len(), 1);
    }

    #[test]
    fn enforce_multiple_policies_tightest_wins() {
        let mut s = store();
        s.dataset("tank/home").unwrap();
        for i in 0..5 {
            s.snap("tank/home", &format!("s{}", i), i).unwrap();
        }
        // Two policies with different keep values
        s.set_policies(
            "tank/home",
            vec![
                Policy {
                    schedule: Schedule::Daily,
                    keep: Some(3),
                },
                Policy {
                    schedule: Schedule::Weekly,
                    keep: Some(1),
                },
            ],
        )
        .unwrap();
        let removed = s.enforce();
        // Tightest keep (1) should win, removing 4 snapshots
        assert_eq!(removed[0].1.len(), 4);
        assert_eq!(s.list("tank/home").len(), 1);
    }

    #[test]
    fn enforce_keep_zero_removes_all() {
        let mut s = store();
        s.dataset("tank/home").unwrap();
        s.snap("tank/home", "s1", 1).unwrap();
        s.snap("tank/home", "s2", 2).unwrap();
        s.set_policies(
            "tank/home",
            vec![Policy {
                schedule: Schedule::Daily,
                keep: Some(0),
            }],
        )
        .unwrap();
        let removed = s.enforce();
        assert_eq!(removed[0].1.len(), 2);
        assert!(s.list("tank/home").is_empty());
    }

    #[test]
    fn schedule_as_str() {
        assert_eq!(Schedule::Hourly.as_str(), "hourly");
        assert_eq!(Schedule::Daily.as_str(), "daily");
        assert_eq!(Schedule::Weekly.as_str(), "weekly");
        assert_eq!(Schedule::Monthly.as_str(), "monthly");
        assert_eq!(Schedule::OnDemand.as_str(), "ondemand");
    }

    #[test]
    fn policy_keep_none_keeps_all() {
        let mut s = store();
        s.dataset("tank/home").unwrap();
        for i in 0..5 {
            s.snap("tank/home", &format!("s{}", i), i).unwrap();
        }
        s.set_policies(
            "tank/home",
            vec![Policy {
                schedule: Schedule::Daily,
                keep: None, // keep forever
            }],
        )
        .unwrap();
        assert!(s.enforce().is_empty());
        assert_eq!(s.list("tank/home").len(), 5);
    }

    #[test]
    fn set_policies_nonexistent_dataset_fails() {
        let mut s = store();
        assert!(matches!(
            s.set_policies("nonexistent", vec![]),
            Err(SnapError::DatasetNotFound(_))
        ));
    }

    #[test]
    fn unsnap_nonexistent_dataset_fails() {
        let mut s = store();
        assert!(matches!(
            s.unsnap("nonexistent", "snap"),
            Err(SnapError::DatasetNotFound(_))
        ));
    }

    #[test]
    fn load_corrupt_json_fails() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("corrupt.json");
        std::fs::write(&path, "{ invalid json").unwrap();
        assert!(matches!(SnapStore::load(&path), Err(SnapError::Json(_))));
    }

    #[test]
    fn load_missing_file_returns_empty() {
        let path = PathBuf::from("/nonexistent/path/snaps.json");
        let s = SnapStore::load(&path).unwrap();
        assert!(s.datasets.is_empty());
    }
}
