//! The limit of base scans per project and hour (`compare.base_scan_per_hour`, ADR 0305).
//!
//! Every scan of a base takes a work folder and reads a foreign tree, so a client that asks again
//! and again would keep the machine busy. The start times of the last hour are kept in a small
//! file of the project next to the work folders; a program that starts a scan reads it, drops
//! what is older than an hour and refuses the start if the limit is reached. The file is locked
//! while it is read and written, so two programs count the same starts.

use std::fs::File;
use std::io::{Read, Seek, Write};
use std::path::PathBuf;

use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::ProjectId;

use crate::base_work_dir::{base_dir, make_private_dir, open_lock};
use crate::consts::{BASE_RATE_FILE_SUFFIX, BASE_RATE_LINE_END, BASE_RATE_WINDOW_SECONDS};
use crate::locations::Locations;

/// Counts a start at `now` (seconds since the Unix epoch) for `project`, or refuses it.
///
/// # Errors
/// `CMP-406` if `per_hour` starts happened in the last hour already, `CMP-405` if the file of the
/// counts cannot be used (the start is refused rather than left uncounted).
pub(crate) fn admit(
    locations: &Locations,
    (ledger, project): (&str, ProjectId),
    per_hour: u32,
    now: u64,
) -> Result<(), CodedError> {
    let failed = || CodedError::new(ErrorCode::BaseWorkFailed);
    make_private_dir(&base_dir(locations))?;
    let mut file = open(locations, ledger, project).map_err(|_| failed())?;
    fs4::FileExt::lock(&file).map_err(|_| failed())?;
    let outcome = count_and_store(&mut file, per_hour, now);
    let _unlocked = fs4::FileExt::unlock(&file);
    outcome
}

fn open(locations: &Locations, ledger: &str, project: ProjectId) -> std::io::Result<File> {
    let base = base_dir(locations);
    let name = [
        ledger,
        project.get().to_string().as_str(),
        BASE_RATE_FILE_SUFFIX,
    ]
    .concat();
    let path: PathBuf = base.join(name);
    open_lock(&path)
}

/// Reads the starts of the last hour, refuses if there are `per_hour`, else stores them with `now`.
fn count_and_store(file: &mut File, per_hour: u32, now: u64) -> Result<(), CodedError> {
    let failed = || CodedError::new(ErrorCode::BaseWorkFailed);
    let mut text = String::new();
    file.read_to_string(&mut text).map_err(|_| failed())?;
    let since = now.saturating_sub(BASE_RATE_WINDOW_SECONDS);
    let mut starts: Vec<u64> = text
        .lines()
        .filter_map(|line| line.trim().parse().ok())
        .filter(|start| (since + 1..=now).contains(start))
        .collect();
    let allowed = usize::try_from(per_hour).unwrap_or(usize::MAX);
    if starts.len() >= allowed {
        return Err(CodedError::new(ErrorCode::BaseScanRateLimited));
    }
    starts.push(now);
    let lines: Vec<String> = starts.iter().map(u64::to_string).collect();
    let out = lines.join(BASE_RATE_LINE_END);
    file.rewind().map_err(|_| failed())?;
    file.set_len(0).map_err(|_| failed())?;
    file.write_all(out.as_bytes()).map_err(|_| failed())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base_work_dir::tests::world;
    use crate::consts::{BASE_RATE_FILE_PREFIX, WORK_RATE_FILE_PREFIX};
    use codeskimr_codes::Coded as _;

    #[test]
    fn the_start_over_the_limit_is_refused_until_an_hour_has_passed() {
        let (_root, locations) = world();
        let project = ProjectId::new(1);
        for second in [100, 200, 300] {
            admit(&locations, (BASE_RATE_FILE_PREFIX, project), 3, second).unwrap();
        }
        let refused = admit(&locations, (BASE_RATE_FILE_PREFIX, project), 3, 400).unwrap_err();
        assert_eq!(refused.code(), ErrorCode::BaseScanRateLimited);
        admit(
            &locations,
            (BASE_RATE_FILE_PREFIX, project),
            3,
            100 + BASE_RATE_WINDOW_SECONDS + 1,
        )
        .unwrap();
    }

    #[test]
    fn a_start_time_in_the_future_does_not_count() {
        let (_root, locations) = world();
        let project = ProjectId::new(1);
        // The clock was set forward once and back again: that start must not block the project.
        admit(&locations, (BASE_RATE_FILE_PREFIX, project), 1, 1_000_000).unwrap();
        admit(&locations, (BASE_RATE_FILE_PREFIX, project), 1, 100).unwrap();
    }

    #[test]
    fn a_refused_start_is_not_counted_and_projects_count_apart() {
        let (_root, locations) = world();
        admit(
            &locations,
            (BASE_RATE_FILE_PREFIX, ProjectId::new(1)),
            1,
            100,
        )
        .unwrap();
        assert!(
            admit(
                &locations,
                (BASE_RATE_FILE_PREFIX, ProjectId::new(1)),
                1,
                101
            )
            .is_err()
        );
        admit(
            &locations,
            (BASE_RATE_FILE_PREFIX, ProjectId::new(2)),
            1,
            101,
        )
        .unwrap();
        admit(
            &locations,
            (BASE_RATE_FILE_PREFIX, ProjectId::new(1)),
            1,
            100 + BASE_RATE_WINDOW_SECONDS + 1,
        )
        .unwrap();
    }

    #[test]
    fn the_scans_of_work_states_count_apart_from_the_bases_of_the_user() {
        let (_root, locations) = world();
        let project = ProjectId::new(1);
        admit(&locations, (WORK_RATE_FILE_PREFIX, project), 1, 100).unwrap();
        assert!(admit(&locations, (WORK_RATE_FILE_PREFIX, project), 1, 101).is_err());
        admit(&locations, (BASE_RATE_FILE_PREFIX, project), 1, 101).unwrap();
    }
}
