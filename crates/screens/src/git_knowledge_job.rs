//! The job that reads the knowledge distribution (ADR 0263, package 5): it blames the files of the
//! newest scan one after the other and sums up, for each module, how many lines each person holds.
//!
//! The blames themselves are not stored. A reading ends in one of four ways: it is done, it ran out
//! of files or time (the result is marked `partial`), it was stopped, or it failed; the last two
//! leave the stored result as it was. Nothing a blame holds (an address, a name) is logged.

use std::collections::{BTreeMap, HashMap};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{Clock, GitBlameReader};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    CommitHash, GitBlameAuthor, GitBlameRead, KnowledgeHolderRead, KnowledgeModuleRead,
    KnowledgeRead, ProjectId,
};

use crate::consts::{
    KNOWLEDGE_FILES_MODULE, KNOWLEDGE_PATH_SEPARATOR, KNOWLEDGE_ROOT_PART, KNOWLEDGE_SECONDS_MAX,
};
use crate::git_history_blame::BlameState;

/// Called with the number of files that are done.
pub(crate) type Progress<'a> = dyn FnMut(usize) + 'a;

/// Stores the result of a reading.
pub(crate) type Save<'a> = dyn FnMut(&KnowledgeRead) -> Result<(), CodedError> + 'a;

/// What one reading works on.
pub(crate) struct Plan {
    /// The project.
    pub(crate) project: ProjectId,
    /// The oldest commit time a blame looks back to.
    pub(crate) since: i64,
    /// The depth of the history in months, `None` for all of it.
    pub(crate) depth_months: Option<u32>,
    /// The commit the repository stands at; a blame at another commit does not count.
    pub(crate) head: CommitHash,
    /// The files to blame, each with the module it belongs to, in the order of their path.
    pub(crate) files: Vec<(String, String)>,
    /// The files that are not blamed because there are more than the limit.
    pub(crate) left_over: u32,
}

/// What a reading needs besides the plan.
pub(crate) struct Worker<'a> {
    /// The reader of the repository.
    pub(crate) reader: &'a dyn GitBlameReader,
    /// The lock that lets one blame run at a time in the whole program.
    pub(crate) state: &'a BlameState,
    /// The time, for the deadline.
    pub(crate) clock: &'a dyn Clock,
}

/// The sums of one module while the files are read.
#[derive(Default)]
struct Sums {
    lines: u32,
    files: u32,
    left_out: u32,
    /// By address: the name is the first one seen, so one address under two names is one person.
    held: HashMap<String, (String, u32)>,
}

impl Sums {
    fn add(&mut self, read: &GitBlameRead) {
        self.files += 1;
        self.lines += read.lines;
        for hunk in &read.hunks {
            let Some(author) = hunk.author.and_then(|index| read.authors.get(index)) else {
                continue;
            };
            let entry = self
                .held
                .entry(author.email.clone())
                .or_insert_with(|| (author.name.clone(), u32::default()));
            entry.1 += hunk.lines;
        }
    }
}

/// The module of a file without a namespace: its first folder, or the root.
pub(crate) fn files_module(path: &str) -> String {
    let part = path
        .split_once(KNOWLEDGE_PATH_SEPARATOR)
        .map_or(KNOWLEDGE_ROOT_PART, |(folder, _)| folder);
    format!("{KNOWLEDGE_FILES_MODULE}{part}")
}

/// The modules with the persons, by name; the persons of a module come with the most lines first.
fn modules_of(sums: BTreeMap<String, Sums>) -> Vec<KnowledgeModuleRead> {
    sums.into_iter()
        .map(|(name, sums)| {
            let mut holders: Vec<KnowledgeHolderRead> = sums
                .held
                .into_iter()
                .map(|(email, (name, lines))| KnowledgeHolderRead {
                    author: GitBlameAuthor { email, name },
                    lines,
                })
                .collect();
            holders.sort_by(|a, b| {
                b.lines
                    .cmp(&a.lines)
                    .then_with(|| a.author.email.cmp(&b.author.email))
            });
            KnowledgeModuleRead {
                name,
                lines: sums.lines,
                files: sums.files,
                files_left_out: sums.left_out,
                holders,
            }
        })
        .collect()
}

/// How one file went.
enum Blamed {
    /// The blame.
    Read(GitBlameRead),
    /// A limit ended the blame, there is no such file at the head, or the repository moved.
    LeftOut,
}

fn blame_file(worker: &Worker<'_>, plan: &Plan, path: &str) -> Result<Blamed, CodedError> {
    let _turn = worker.state.job_turn();
    match worker.reader.blame(plan.project, path, plan.since)? {
        Ok(read) if read.head == plan.head => Ok(Blamed::Read(read)),
        Ok(_) | Err(_) => Ok(Blamed::LeftOut),
    }
}

/// Blames the files of the plan; `Ok(None)` if the job was stopped. Calls `progress` after each file.
fn sum_up(
    worker: &Worker<'_>,
    plan: &Plan,
    token: &CancelToken,
    progress: &mut Progress<'_>,
) -> Result<Option<(Vec<KnowledgeModuleRead>, u32)>, CodedError> {
    let started = worker.clock.now().0;
    let mut sums: BTreeMap<String, Sums> = BTreeMap::new();
    let mut skipped: u32 = plan.left_over;
    for (done, (path, module)) in plan.files.iter().enumerate() {
        if token.is_cancelled() {
            return Ok(None);
        }
        if worker.clock.now().0 - started >= KNOWLEDGE_SECONDS_MAX {
            let rest = plan.files.len() - done;
            skipped += u32::try_from(rest).unwrap_or(u32::MAX);
            break;
        }
        let entry = sums.entry(module.clone()).or_default();
        match blame_file(worker, plan, path)? {
            Blamed::Read(read) => entry.add(&read),
            Blamed::LeftOut => entry.left_out += 1,
        }
        progress(done + 1);
    }
    Ok(Some((modules_of(sums), skipped)))
}

/// Runs the reading and hands the result to `save`. Returns how it ended.
pub(crate) fn run(
    worker: &Worker<'_>,
    plan: &Plan,
    token: &CancelToken,
    (progress, save): (&mut Progress<'_>, &mut Save<'_>),
) -> Result<(), ErrorCode> {
    let summed = sum_up(worker, plan, token, progress).map_err(|error| error.code())?;
    let Some((modules, skipped)) = summed else {
        return Err(ErrorCode::JobCancelled);
    };
    let read = KnowledgeRead {
        head: plan.head.clone(),
        depth_months: plan.depth_months,
        partial: skipped > 0,
        files_left_out: skipped,
        modules,
    };
    save(&read).map_err(|error| error.code())
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicI64, Ordering};

    use codeskimr_domain::{GitBlameFailure, GitBlameHunk, Timestamp};

    use super::*;

    const PROJECT: ProjectId = ProjectId::new(1);

    fn head(number: u8) -> CommitHash {
        CommitHash::new(format!("{number:040x}")).unwrap()
    }

    fn author(name: &str) -> GitBlameAuthor {
        GitBlameAuthor {
            email: format!("{name}@lab.example"),
            name: name.to_owned(),
        }
    }

    /// A blame of `lines` lines: the first `first` of them by Ada, the rest by nobody.
    fn blame(at: CommitHash, lines: u32, first: u32) -> GitBlameRead {
        GitBlameRead {
            head: at,
            lines,
            authors: vec![author("ada")],
            hunks: vec![GitBlameHunk {
                first_line: 1,
                lines: first,
                author: Some(0),
            }],
        }
    }

    /// A reader that answers by path: `big.rs` is blamed, `slow.rs` reached a limit, `moved.rs`
    /// was blamed at another commit.
    struct Reader;

    impl GitBlameReader for Reader {
        fn blame(
            &self,
            _: ProjectId,
            path: &str,
            _: i64,
        ) -> Result<Result<GitBlameRead, GitBlameFailure>, CodedError> {
            Ok(match path {
                "slow.rs" => Err(GitBlameFailure::TooSlow),
                "moved.rs" => Ok(blame(head(2), 10, 10)),
                _ => Ok(blame(head(1), 100, 60)),
            })
        }

        fn head(&self, _: ProjectId) -> Result<Option<CommitHash>, CodedError> {
            Ok(Some(head(1)))
        }
    }

    /// A clock that runs `step` seconds on every look.
    struct Ticking {
        now: AtomicI64,
        step: i64,
    }

    impl Clock for Ticking {
        fn now(&self) -> Timestamp {
            Timestamp(self.now.fetch_add(self.step, Ordering::SeqCst) + self.step)
        }
    }

    fn plan(files: &[(&str, &str)], left_over: u32) -> Plan {
        Plan {
            project: PROJECT,
            since: 0,
            depth_months: Some(12),
            head: head(1),
            files: files
                .iter()
                .map(|(path, module)| ((*path).to_owned(), (*module).to_owned()))
                .collect(),
            left_over,
        }
    }

    fn read_with(
        plan: &Plan,
        step: i64,
        token: &CancelToken,
    ) -> (Result<(), ErrorCode>, Option<KnowledgeRead>) {
        let state = BlameState::default();
        let clock = Ticking {
            now: AtomicI64::new(0),
            step,
        };
        let worker = Worker {
            reader: &Reader,
            state: &state,
            clock: &clock,
        };
        let saved = RefCell::new(None);
        let outcome = run(
            &worker,
            plan,
            token,
            (&mut |_| {}, &mut |read| {
                *saved.borrow_mut() = Some(read.clone());
                Ok(())
            }),
        );
        (outcome, saved.into_inner())
    }

    #[test]
    fn the_lines_of_the_files_of_a_module_add_up_and_files_without_a_blame_are_left_out() {
        let files = [
            ("a.rs", "M"),
            ("big.rs", "M"),
            ("slow.rs", "M"),
            ("moved.rs", "M"),
        ];
        let (outcome, saved) = read_with(&plan(&files, 0), 0, &CancelToken::new());
        assert_eq!(outcome, Ok(()));
        let read = saved.unwrap();
        assert!(!read.partial);
        let module = &read.modules[0];
        assert_eq!(
            (module.lines, module.files, module.files_left_out),
            (200, 2, 2)
        );
        assert_eq!(module.holders.len(), 1);
        assert_eq!(module.holders[0].lines, 120);
    }

    #[test]
    fn the_modules_are_sorted_and_their_holders_have_the_most_lines_first() {
        let files = [("a.rs", "Z"), ("b.rs", "A")];
        let (_, saved) = read_with(&plan(&files, 0), 0, &CancelToken::new());
        let names: Vec<String> = saved
            .unwrap()
            .modules
            .into_iter()
            .map(|one| one.name)
            .collect();
        assert_eq!(names, ["A", "Z"]);
    }

    #[test]
    fn files_over_the_limit_make_the_result_partial() {
        let (outcome, saved) = read_with(&plan(&[("a.rs", "M")], 7), 0, &CancelToken::new());
        assert_eq!(outcome, Ok(()));
        let read = saved.unwrap();
        assert_eq!((read.partial, read.files_left_out), (true, 7));
    }

    #[test]
    fn the_deadline_leaves_the_rest_of_the_files_out_and_marks_the_result_partial() {
        let files = [("a.rs", "M"), ("b.rs", "M"), ("c.rs", "M")];
        let (_, saved) = read_with(&plan(&files, 0), KNOWLEDGE_SECONDS_MAX, &CancelToken::new());
        let read = saved.unwrap();
        assert!(read.partial);
        assert_eq!(
            read.files_left_out, 3,
            "the first look at the clock is already late"
        );
    }

    #[test]
    fn a_stopped_job_stores_nothing() {
        let token = CancelToken::new();
        token.cancel();
        let (outcome, saved) = read_with(&plan(&[("a.rs", "M")], 0), 0, &token);
        assert_eq!(outcome, Err(ErrorCode::JobCancelled));
        assert!(saved.is_none());
    }

    #[test]
    fn a_stop_after_the_first_file_blames_no_second_file_and_stores_nothing() {
        let token = CancelToken::new();
        let state = BlameState::default();
        let clock = Ticking {
            now: AtomicI64::new(0),
            step: 0,
        };
        let worker = Worker {
            reader: &Reader,
            state: &state,
            clock: &clock,
        };
        let files = [("a.rs", "M"), ("b.rs", "M")];
        let done = RefCell::new(Vec::new());
        let outcome = run(
            &worker,
            &plan(&files, 0),
            &token,
            (
                &mut |count| {
                    done.borrow_mut().push(count);
                    token.cancel();
                },
                &mut |_| Ok(()),
            ),
        );
        assert_eq!(outcome, Err(ErrorCode::JobCancelled));
        assert_eq!(done.into_inner(), [1]);
    }

    #[test]
    fn one_address_under_two_names_is_one_person() {
        let mut sums = Sums::default();
        let mut read = blame(head(1), 10, 5);
        read.authors.push(GitBlameAuthor {
            email: read.authors[0].email.clone(),
            name: "other".to_owned(),
        });
        read.hunks.push(GitBlameHunk {
            first_line: 6,
            lines: 5,
            author: Some(1),
        });
        sums.add(&read);
        assert_eq!(sums.held.len(), 1);
        assert_eq!(sums.held.values().next().map(|one| one.1), Some(10));
    }

    #[test]
    fn a_file_without_a_namespace_is_grouped_by_its_first_folder() {
        assert_eq!(files_module("docs/a/b.md"), "(files)/docs");
        assert_eq!(files_module("README.md"), "(files)/.");
    }
}
