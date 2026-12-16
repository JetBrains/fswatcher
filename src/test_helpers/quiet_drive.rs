use std::{
    panic::{self, AssertUnwindSafe},
    path::{Path, PathBuf},
    process::Command,
};

/// Runs `body` with the root of a drive that nothing else writes to, for testing the cancellation of directory reads.
///
/// The Windows backend reads the changes of a whole drive, and any change on the drive completes the pending read.
/// A read that the backend has failed to cancel ends with the next change all the same, so on a busy drive, such as
/// the system one, a test cannot tell a cancelled read from a completed one. On this drive the only changes are the
/// test's own, and a read that is not cancelled stays pending.
///
/// The drive is a `subst` letter for a fresh temporary directory. It is removed once `body` returns or panics.
pub fn with_quiet_drive<T>(body: impl FnOnce(&Path) -> T) -> T {
    let dir = tempfile::tempdir().unwrap();
    let drive = ('M'..='Z')
        .rev()
        .map(|letter| format!("{letter}:"))
        .find(|drive| {
            !PathBuf::from(format!("{drive}\\")).exists() && Command::new("subst").arg(drive).arg(dir.path()).status().unwrap().success()
        })
        .expect("a free drive letter for subst");
    let result = panic::catch_unwind(AssertUnwindSafe(|| body(&PathBuf::from(format!("{drive}\\")))));
    let removed = Command::new("subst").arg(&drive).arg("/D").status();
    match result {
        Ok(value) => {
            assert!(removed.unwrap().success(), "failed to remove the drive {drive}");
            value
        }
        Err(panic) => panic::resume_unwind(panic),
    }
}
