use crate::error::{ImorgonError, Result};
use std::fs::{File, TryLockError};
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

const WAIT_LIMIT: Duration = Duration::from_secs(30);
const RETRY_EVERY: Duration = Duration::from_millis(10);

/// Exclusive right to change the task repository, held until dropped.
///
/// Take it before loading the tasks you are about to change, so that no other process can write
/// between your load and your commit. It is not reentrant.
#[derive(Debug)]
pub struct RepoLock {
    _file: File,
}

impl RepoLock {
    pub fn acquire(repo_path: &Path) -> Result<Self> {
        Self::acquire_within(repo_path, WAIT_LIMIT)
    }

    fn acquire_within(repo_path: &Path, limit: Duration) -> Result<Self> {
        let dir = repo_path.join(".git").join("imorgon");
        std::fs::create_dir_all(&dir)?;
        let file = File::create(dir.join("lock"))?;
        let started = Instant::now();

        loop {
            match file.try_lock() {
                Ok(()) => return Ok(RepoLock { _file: file }),
                Err(TryLockError::WouldBlock) if started.elapsed() < limit => sleep(RETRY_EVERY),
                Err(TryLockError::WouldBlock) => {
                    return Err(ImorgonError::Conflict(
                        "another imorgon process is still writing; nothing was changed, try again"
                            .to_string(),
                    ));
                }
                Err(TryLockError::Error(e)) => return Err(e.into()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_lock_excludes_others_until_dropped() {
        let repo = tempfile::tempdir().unwrap();
        let held = RepoLock::acquire(repo.path()).unwrap();

        let refused = RepoLock::acquire_within(repo.path(), Duration::ZERO);
        assert!(matches!(refused, Err(ImorgonError::Conflict(_))));

        drop(held);
        RepoLock::acquire_within(repo.path(), Duration::ZERO).unwrap();
    }
}
