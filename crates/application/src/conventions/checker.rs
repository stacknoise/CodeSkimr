//! The use case: discover, analyse, check.

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{FolderPath, LanguageId, Permission, RelativePath, SnapshotId};
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};

use super::allowed::is_allowed;
use super::baseline::Baseline;
use super::duplicates::{Fingerprinted, duplicates};
use super::known::KnownSource;
use super::layering::{can_be_checked, layering};
use super::length::{
    Callable, callables, too_complex, too_long, too_many_parameters, with_literals,
};
use super::model::{
    CheckReport, CheckRequest, Finding, RuleSeverities, StoredProject, Unchecked, UncheckedLanguage,
};
use super::stored::{Rules, against_stored};
use crate::access;
use crate::cancel::CancelToken;
use crate::config::Conventions;
use crate::consts::{
    BUILD_SCRIPT, CHECK_ALLOW_MARKER, CHECK_ALLOW_PARAMETERS_MARKER, CHECK_FIRST_ID,
    CHECK_SNAPSHOT_ID, FILE_ID_BLOCK, MIN_WORKERS, PATH_SEPARATOR, TOOLS_FOLDER,
};
use crate::error::CodedError;
use crate::ids::IdSequence;
use crate::ports::{
    AnalyzeRequest, DiscoveredFile, FileAnalyzer, FileDiscovery, FileFacts, SourceText,
    SymbolFingerprints,
};
use crate::selection::Selection;
use crate::workers::analyze_workers;

/// A file after analysis, with the callables it declares.
struct Analysed {
    path: RelativePath,
    language: LanguageId,
    callables: Vec<Callable>,
    /// The fingerprints of the callables that have some, found by the id of the callable.
    prints: Vec<SymbolFingerprints>,
}

/// Checks files against the code rules of blueprint section 3.
pub struct ConventionChecker {
    discovery: Arc<dyn FileDiscovery>,
    analyzer: Arc<dyn FileAnalyzer>,
    text: Arc<dyn SourceText>,
    limits: Conventions,
    /// `conventions.test_patterns` compiled once; a pattern that does not compile was refused when
    /// the settings were read, so none is lost here.
    test_patterns: GlobSet,
}

impl ConventionChecker {
    /// Builds the checker over the same ports a scan uses. The analyzer must have fingerprints
    /// switched on, otherwise no duplicate is found. `text` is read for the marker that exempts a
    /// pure mapping function from `CHK-102` (ADR 0070).
    #[must_use]
    pub fn new(
        discovery: Arc<dyn FileDiscovery>,
        analyzer: Arc<dyn FileAnalyzer>,
        text: Arc<dyn SourceText>,
        limits: Conventions,
    ) -> Self {
        let test_patterns = test_pattern_set(&limits.test_patterns);
        Self {
            discovery,
            analyzer,
            text,
            limits,
            test_patterns,
        }
    }

    /// The limits this checker applies.
    #[must_use]
    pub fn limits(&self) -> &Conventions {
        &self.limits
    }

    /// Analyses the selected files and reports every violation.
    ///
    /// Files that cannot be analysed (a language without a pack, a parse timeout) do not stop the
    /// check; they are listed in `unchecked`. Nothing is stored.
    ///
    /// # Errors
    /// - `AUTH-401` if the caller may not read source.
    /// - A coded failure of the file discovery, for example `SRC-201` or `SRC-501`.
    pub fn check(&self, request: &CheckRequest<'_>) -> Result<CheckReport, CodedError> {
        self.run(request, None)
    }

    /// The same check as [`Self::check`], but a file whose functions `known` holds is not
    /// analysed again (ADR 0303): its figures are those the store kept, so the report is the one
    /// `check` gives, found without reading the files.
    ///
    /// # Errors
    /// The failures of [`Self::check`], and those of `known`.
    pub fn check_known(
        &self,
        request: &CheckRequest<'_>,
        known: &dyn KnownSource,
    ) -> Result<CheckReport, CodedError> {
        self.run(request, Some(known))
    }

    fn run(
        &self,
        request: &CheckRequest<'_>,
        known: Option<&dyn KnownSource>,
    ) -> Result<CheckReport, CodedError> {
        access::require(request.principal, Permission::ReadSource)?;
        let selection = Selection::new(request.paths);
        let never = CancelToken::new();
        let cancel = request.cancel.unwrap_or(&never);
        let files = self.discovery.discover(request.root, &[], cancel)?;
        let (analysed, unchecked) =
            self.analyse_wanted(request, &files, (&selection, cancel, known))?;
        let unmatched = selection.unmatched(&files);
        self.report(
            &analysed,
            (request.stored.as_ref(), request.root),
            (unchecked, unmatched),
        )
        .map(|report| self.without_disabled(report))
        .and_then(|mut report| {
            Baseline::load(
                self.text.as_ref(),
                request.baseline_root.unwrap_or(request.root),
            )?
            .apply(&mut report);
            Ok(report)
        })
    }

    /// Analyses the files that the check looks at: the selected ones that are no tests. Files that
    /// cannot be analysed come back as `unchecked`.
    ///
    /// # Errors
    /// `ScanCancelled` if the token was raised while the files were analysed.
    fn analyse_wanted(
        &self,
        request: &CheckRequest<'_>,
        files: &[DiscoveredFile],
        (selection, cancel, known): (&Selection, &CancelToken, Option<&dyn KnownSource>),
    ) -> Result<(Vec<Analysed>, Vec<Unchecked>), CodedError> {
        let wanted = |file: &&DiscoveredFile| {
            selection.contains(&file.path)
                && !in_test_folder(&file.path, &self.limits.test_folders)
                && !self.test_patterns.is_match(file.path.as_str())
                && !self.analyzer.is_test_file(&file.language, &file.path)
        };
        let wanted_files: Vec<&DiscoveredFile> = files.iter().filter(wanted).collect();
        let (mut analysed, due) = Self::take_known(&wanted_files, known)?;
        let outcomes = self.analyse_all(request, &due);
        if cancel.is_cancelled() {
            return Err(CodedError::new(ErrorCode::ScanCancelled));
        }
        let mut unchecked = Vec::new();
        for (file, outcome) in due.iter().zip(outcomes) {
            match outcome {
                Ok(done) => analysed.push(done),
                Err(error) => unchecked.push(Unchecked {
                    path: file.path.clone(),
                    code: error.code(),
                }),
            }
        }
        Ok((analysed, unchecked))
    }

    /// The files of `wanted` that `known` holds, as analysed files, and the others, which are
    /// analysed now.
    fn take_known<'f>(
        wanted: &[&'f DiscoveredFile],
        known: Option<&dyn KnownSource>,
    ) -> Result<(Vec<Analysed>, Vec<&'f DiscoveredFile>), CodedError> {
        let Some(source) = known else {
            return Ok((Vec::new(), wanted.to_vec()));
        };
        let held = source.known(wanted)?;
        let (mut taken, mut rest) = (Vec::new(), Vec::new());
        for file in wanted {
            match held.of(file) {
                Some(found) => taken.push(Analysed {
                    path: file.path.clone(),
                    language: file.language.clone(),
                    callables: found.callables,
                    prints: found.prints,
                }),
                None => rest.push(*file),
            }
        }
        Ok((taken, rest))
    }

    /// `report` without the findings of the rules that are switched off (ADR 0134). Those rules
    /// are listed in `not_checked`, so a clean report never reads as "all rules are met" when a
    /// project file has switched some of them off.
    fn without_disabled(&self, mut report: CheckReport) -> CheckReport {
        let off = |code: ErrorCode| self.limits.disabled_rules.iter().any(|id| id == code.id());
        if self.limits.disabled_rules.is_empty() {
            return report;
        }
        report.findings.retain(|finding| !off(finding.code));
        for code in SWITCHABLE_RULES.iter().copied().filter(|code| off(*code)) {
            if !report.not_checked.contains(&code) {
                report.not_checked.push(code);
            }
        }
        report.not_checked.sort_by_key(|code| code.id());
        report
    }

    /// Analyses `due` on all cores. The result keeps the order of `due` and holds one entry per
    /// file, and every file draws its ids from a block of its own, so the facts do not depend on
    /// which worker was faster. A worker that panics leaves its files without a result: each of
    /// them is reported as an internal failure and no other file takes its place.
    /// A raised `request.cancel` stops the workers before their next file.
    fn analyse_all(
        &self,
        request: &CheckRequest<'_>,
        due: &[&DiscoveredFile],
    ) -> Vec<Result<Analysed, CodedError>> {
        let next = AtomicUsize::new(0);
        let workers = analyze_workers(0).min(due.len().max(MIN_WORKERS));
        let done: Vec<(usize, Result<Analysed, CodedError>)> = thread::scope(|scope| {
            let handles: Vec<_> = (0..workers)
                .map(|_| scope.spawn(|| self.analyse_next(request, due, &next)))
                .collect();
            handles
                .into_iter()
                .flat_map(|handle| handle.join().unwrap_or_default())
                .collect()
        });
        let mut slots: Vec<Option<Result<Analysed, CodedError>>> =
            due.iter().map(|_| None).collect();
        for (index, result) in done {
            if let Some(slot) = slots.get_mut(index) {
                *slot = Some(result);
            }
        }
        slots
            .into_iter()
            .map(|slot| {
                slot.unwrap_or_else(|| Err(CodedError::new(ErrorCode::UnexpectedInternalError)))
            })
            .collect()
    }

    /// One worker of [`Self::analyse_all`]: takes files until none is left.
    fn analyse_next(
        &self,
        request: &CheckRequest<'_>,
        due: &[&DiscoveredFile],
        next: &AtomicUsize,
    ) -> Vec<(usize, Result<Analysed, CodedError>)> {
        let mut mine = Vec::new();
        loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(file) = due.get(index) else {
                return mine;
            };
            if request.cancel.is_some_and(CancelToken::is_cancelled) {
                return mine;
            }
            let block = u64::try_from(index).unwrap_or(u64::MAX);
            let first = CHECK_FIRST_ID.saturating_add(block.saturating_mul(FILE_ID_BLOCK));
            let ids = IdSequence::starting_at(first);
            mine.push((index, self.analyse(request, file, &ids)));
        }
    }

    fn analyse(
        &self,
        request: &CheckRequest<'_>,
        file: &DiscoveredFile,
        ids: &IdSequence,
    ) -> Result<Analysed, CodedError> {
        let facts = self.analyzer.analyze(&AnalyzeRequest {
            root: request.root,
            snapshot: SnapshotId::new(CHECK_SNAPSHOT_ID),
            file,
            ids,
            // The check reports files and callables by path, so the package in a name does not matter.
            starting_folder: None,
            packages: &[],
        })?;
        Ok(Analysed {
            path: file.path.clone(),
            language: file.language.clone(),
            callables: callables_of_file(&file.path, &facts),
            prints: facts.fingerprints,
        })
    }

    fn report(
        &self,
        analysed: &[Analysed],
        (stored, root): (Option<&StoredProject<'_>>, &FolderPath),
        (unchecked, unmatched): (Vec<Unchecked>, Vec<String>),
    ) -> Result<CheckReport, CodedError> {
        let mut findings: Vec<Finding> = analysed
            .iter()
            .flat_map(|done| self.measured(&done.callables))
            .collect();
        let items = fingerprinted(analysed);
        let inside = duplicates(
            &items,
            (
                self.limits.duplicate_similarity_percent,
                self.limits.duplicate_min_lines,
            ),
            self.limits.duplicate_max_owners,
        );
        if let Some(stored) = stored {
            findings.extend(self.outside((analysed, &items), stored, &inside)?);
            let files: Vec<RelativePath> = analysed.iter().map(|done| done.path.clone()).collect();
            findings.extend(layering(stored, &files)?);
        }
        findings.extend(inside);
        findings.retain(|finding| !self.allowed(analysed, root, finding));
        findings.sort_by_key(|finding| {
            (
                finding.location.path.clone(),
                finding.location.span.start(),
                finding.code.id(),
            )
        });
        Ok(CheckReport {
            files_checked: u32::try_from(analysed.len()).unwrap_or(u32::MAX),
            findings,
            known: Vec::new(),
            baseline_entries: 0,
            unchecked,
            not_checked: not_checked(analysed, stored),
            not_checked_languages: not_checked_languages(analysed),
            unmatched,
            severities: RuleSeverities::new(&self.limits.warning_rules, &self.limits.info_rules),
        })
    }

    /// Whether `finding` is a copy that its function excuses with the marker (ADR 0070), or a
    /// constructor that only hands its parameters on (ADR 0135) or a plain mapping (ADR 0160).
    fn allowed(&self, analysed: &[Analysed], root: &FolderPath, finding: &Finding) -> bool {
        let marker = match finding.code {
            ErrorCode::DuplicateBlock => CHECK_ALLOW_MARKER,
            ErrorCode::TooManyParameters => CHECK_ALLOW_PARAMETERS_MARKER,
            _ => return false,
        };
        analysed
            .iter()
            .flat_map(|done| &done.callables)
            .find(|callable| callable.location == finding.location)
            .is_some_and(|callable| {
                ((callable.plain_constructor || callable.plain_mapping)
                    && finding.code == ErrorCode::DuplicateBlock)
                    || self.excused(root, callable, (finding.code, marker))
            })
    }

    /// Whether the comment above `callable` excuses the rule of `code`: from the stored marks, or
    /// by asking the source for the `marker`.
    fn excused(
        &self,
        root: &FolderPath,
        callable: &Callable,
        (code, marker): (ErrorCode, &str),
    ) -> bool {
        match callable.excused {
            Some(marks) if code == ErrorCode::DuplicateBlock => marks.copy,
            Some(marks) => marks.parameters,
            None => is_allowed(self.text.as_ref(), root, callable, marker),
        }
    }

    /// The findings about length, cognitive complexity and parameters.
    fn measured(&self, callables: &[Callable]) -> Vec<Finding> {
        let mut findings = too_long(callables, self.limits.max_function_lines);
        findings.extend(too_complex(callables, self.limits.max_cognitive_complexity));
        findings.extend(too_many_parameters(
            callables,
            self.limits.max_parameters,
            self.limits.constructor_parameter_limit(),
        ));
        findings.extend(with_literals(callables));
        findings
    }

    /// Copies of stored code outside the checked files, for the functions `inside` did not report.
    fn outside(
        &self,
        (analysed, items): (&[Analysed], &[Fingerprinted<'_>]),
        stored: &StoredProject<'_>,
        inside: &[Finding],
    ) -> Result<Vec<Finding>, CodedError> {
        let checked: HashSet<RelativePath> =
            analysed.iter().map(|done| done.path.clone()).collect();
        let folders = &self.limits.test_folders;
        // The test patterns of a language pack are asked only for the languages of the checked
        // files: asking for another language would load its pack just for this question.
        let languages: HashSet<&LanguageId> = analysed.iter().map(|done| &done.language).collect();
        let is_test = |path: &RelativePath, language: Option<&LanguageId>| {
            in_test_folder(path, folders)
                || self.test_patterns.is_match(path.as_str())
                || language.is_some_and(|language| {
                    languages.contains(language) && self.analyzer.is_test_file(language, path)
                })
        };
        let rules = Rules {
            minimum_percent: self.limits.duplicate_similarity_percent,
            minimum_lines: self.limits.duplicate_min_lines,
            checked: &checked,
            is_test: &is_test,
        };
        against_stored(items, stored, &rules, inside)
    }
}

/// The rules a project file can switch off (`conventions.disabled_rules`).
const SWITCHABLE_RULES: &[ErrorCode] = &[
    ErrorCode::LiteralFound,
    ErrorCode::DuplicateBlock,
    ErrorCode::FunctionTooLong,
    ErrorCode::ComplexityTooHigh,
    ErrorCode::TooManyParameters,
];

/// Whether a function lacks the figure of a rule.
type Lacks = fn(&Callable) -> bool;

/// The rules whose figure a language pack may not report, with the test for a function without it.
/// `not_checked` and `not_checked_languages` both read this one table, so they cannot disagree.
const PACK_FIGURES: &[(ErrorCode, Lacks)] = &[
    (ErrorCode::ComplexityTooHigh, |callable| {
        callable.cognitive.is_none()
    }),
    (ErrorCode::TooManyParameters, |callable| {
        callable.parameters.is_none()
    }),
    (ErrorCode::LiteralFound, |callable| {
        callable.literals.is_none()
    }),
];

/// The rules this check did not (fully) check: the layering without a stored project that sets
/// limits between its layers (ADR 0082), and the cognitive complexity, the parameters and the
/// literals when a function of a language whose pack does not report them was among the files.
fn not_checked(analysed: &[Analysed], stored: Option<&StoredProject<'_>>) -> Vec<ErrorCode> {
    let mut rules = Vec::new();
    if !stored.is_some_and(|stored| can_be_checked(stored.layers)) {
        rules.push(ErrorCode::LayerViolation);
    }
    let all = || analysed.iter().flat_map(|done| &done.callables);
    rules.extend(
        PACK_FIGURES
            .iter()
            .filter(|(_, lacks)| all().any(lacks))
            .map(|(code, _)| *code),
    );
    rules
}

/// The languages whose pack leaves a rule unjudged, with the number of files that have a function
/// without the figure of the rule (#1852), the rules in the order of their codes and the
/// languages in alphabetical order.
fn not_checked_languages(analysed: &[Analysed]) -> Vec<UncheckedLanguage> {
    let mut rows = Vec::new();
    for &(code, lacks) in PACK_FIGURES {
        let mut files: BTreeMap<&LanguageId, u32> = BTreeMap::new();
        for done in analysed
            .iter()
            .filter(|done| done.callables.iter().any(lacks))
        {
            *files.entry(&done.language).or_default() += 1;
        }
        rows.extend(
            files
                .into_iter()
                .map(|(language, files)| UncheckedLanguage {
                    code,
                    language: language.clone(),
                    files,
                }),
        );
    }
    rows.sort_by(|a, b| {
        (a.code.id(), a.language.as_str()).cmp(&(b.code.id(), b.language.as_str()))
    });
    rows
}

/// The globs of `conventions.test_patterns` as one set; a pattern that does not compile is left out.
pub(crate) fn test_pattern_set(patterns: &[String]) -> GlobSet {
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        if let Ok(glob) = GlobBuilder::new(pattern).literal_separator(true).build() {
            builder.add(glob);
        }
    }
    builder.build().unwrap_or_else(|_| GlobSet::empty())
}

/// Whether a folder on the way to `path` is one of the test folders.
pub(crate) fn in_test_folder(path: &RelativePath, test_folders: &[String]) -> bool {
    let mut parts: Vec<&str> = path.as_str().split(PATH_SEPARATOR).collect();
    parts.pop();
    parts
        .iter()
        .any(|part| test_folders.iter().any(|folder| folder == part))
}

/// The callables of a file as the rules see them: with the literals that R-06 exempts for the file
/// taken off. The check and the data kept per file (ADR 0303) both read the file through this.
pub(super) fn callables_of_file(path: &RelativePath, facts: &FileFacts) -> Vec<Callable> {
    let mut callables = callables(path, facts);
    if allows_literals(path) {
        exempt_literals(&mut callables);
    }
    callables
}

/// Whether R-06 allows the literals of the file: it lies below the top-level tooling folder, or it
/// is a build script.
fn allows_literals(path: &RelativePath) -> bool {
    path.as_str().split(PATH_SEPARATOR).next() == Some(TOOLS_FOLDER)
        || path.as_str().rsplit(PATH_SEPARATOR).next() == Some(BUILD_SCRIPT)
}

/// Takes the literals off the callables of a file that R-06 exempts; a pack that reports none
/// stays `None`, so that the rule is still listed as not checked for it.
fn exempt_literals(callables: &mut [Callable]) {
    for callable in callables
        .iter_mut()
        .filter(|callable| callable.literals.is_some())
    {
        callable.literals = Some(0);
        callable.literal_lines.clear();
    }
}

/// The callables that have fingerprints, paired with them.
fn fingerprinted(analysed: &[Analysed]) -> Vec<Fingerprinted<'_>> {
    analysed
        .iter()
        .flat_map(|done| {
            done.callables.iter().filter_map(|callable| {
                let found = done
                    .prints
                    .iter()
                    .find(|entry| entry.symbol == callable.id)?;
                Some(Fingerprinted {
                    callable,
                    fingerprints: &found.fingerprints,
                })
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::SWITCHABLE_RULES;
    use crate::config::SWITCHABLE_CHECKS;

    #[test]
    fn the_switchable_rules_match_the_list_of_the_project_file() {
        let ids: Vec<&str> = SWITCHABLE_RULES.iter().map(|code| code.id()).collect();
        assert_eq!(ids, SWITCHABLE_CHECKS);
    }
}
