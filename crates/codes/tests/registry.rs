//! Tests of the generated error code API against the real registry.

use std::collections::HashSet;

use codeskimr_codes::{Class, Coded, ErrorCode, Group, Severity};

#[test]
fn ids_are_unique_and_round_trip() {
    let mut seen = HashSet::new();
    for code in ErrorCode::ALL {
        assert!(seen.insert(code.id()), "duplicate id {}", code.id());
        assert_eq!(ErrorCode::from_id(code.id()), Some(code));
    }
    assert_eq!(ErrorCode::from_id("XXX-999"), None);
}

#[test]
fn id_matches_group_and_class() {
    for code in ErrorCode::ALL {
        let expected = format!("{}-{}", code.group().prefix(), code.class().digit());
        assert!(
            code.id().starts_with(&expected),
            "{} vs {expected}",
            code.id()
        );
        assert_eq!(code.message_key(), format!("error-{}", code.id()));
    }
}

#[test]
fn known_codes_carry_their_data() {
    let code = ErrorCode::SourcePathNotFound;
    assert_eq!(code.id(), "SRC-201");
    assert_eq!(code.group(), Group::Src);
    assert_eq!(code.class(), Class::NotFound);
    assert_eq!(code.severity(), Severity::Error);
    assert!(!code.retryable());
    assert!(ErrorCode::GitFetchFailed.retryable());
    assert_eq!(ErrorCode::AmbiguousReference.severity(), Severity::Warning);
    assert_eq!(ErrorCode::ResponseLimitExceeded.severity(), Severity::Info);
    assert_eq!(Severity::Warning.label(), "warning");
}

#[test]
fn appendix_a_is_complete() {
    // 47 codes from blueprint Appendix A plus CFG-103 (WP-17), STO-601 and STO-901 (WP-21),
<<<<<<< HEAD
    // MCP-202 and MCP-203 (WP-26), AUTH-401 (WP-59), CLI-102 (WP-33), API-403, API-601, APP-202 and APP-601 (WP-42), SEC-202 and CLI-103 (WP-73), EXP-201 (WP-75), PRJ-303 (cancelling a scan, #168), RES-101, RES-302 and RES-501 (SCIP import, ADR 0033), RES-303 (symbols created by level 2, ADR 0055), RES-201, RES-502, RES-503, RES-504, RES-601, SEC-301 and SEC-403 (indexer runner, ADR 0033), API-502 and API-503 (server limits, #88), PRJ-501 (parallel scans, #125), CHK-106 (parameter limit, ADR 0048), APP-602 (embedded language packs, #327), CFG-104 (layers written from the UI, ADR 0065), APP-603 (tray start, ADR 0067), ANN-101, ANN-102, ANN-103, ANN-104, ANN-105, ANN-201, ANN-202 and ANN-301 (annotations and alerts, ADR 0068), CFG-105, APP-604 and API-504 (level 2 switch, ADR 0071), PRJ-502 (scan report, ADR 0072), PRS-102 (a source file that cannot be read is left out of the scan, #621), RES-304 (candidate limit, ADR 0084), PRJ-503 (memory limit of a scan, ADR 0087), EXP-501 and EXP-502 (one export per project, size limit, ADR 0090), PRJ-102 (display name of a project), PRJ-103 (scope of a project, ADR 0102), CHK-107 (architecture rules, ADR 0104), CMP-101, CMP-201 and CMP-301 (scan comparison, ADR 0097), APP-605 (open the project file, ADR 0111), CFG-106 (project file changed while it was edited, #811), APP-606 and APP-607 (log folder and log file, ADR 0115), PRJ-304 (one convention check per project, ADR 0116), PRS-103 (files with syntax errors, #713), JOB-101 (stop a scan of another program, ADR 0120), JOB-102 (cancel statistics or export, ADR 0131), PRJ-504 (no language with a level 2, ADR 0128), CFG-107 (a bridge rule that links too many places, ADR 0126), STO-502 (not enough room to shrink the project file, ADR 0133), PRJ-104 (number of kept scans, ADR 0133), PRJ-105 (number of last scans, ADR 0155), MCP-204 (MCP switched off, ADR 0131), CFG-108 (baseline of known findings, ADR 0142), INS-101, INS-102, INS-103, INS-104, INS-201, INS-301, INS-401, INS-501 and INS-502 (instructions for agents, ADR 0153), CMP-401 and CMP-402 (two symbols side by side, ADR 0154), XPL-201, XPL-202, XPL-203, XPL-301 and XPL-501 (explanation of code, ADR 0158), XPL-401, XPL-402, XPL-403, XPL-404, XPL-502, XPL-601, XPL-602 and XPL-603 (AI explanation, ADR 0187), XPL-604 (too many AI requests at once, ADR 0199), XPL-204 and XPL-503 (AI code review, ADR 0257), RES-305 (too little material for a level 2 verdict, ADR 0170), CFG-109 (layers as an inline array, #487), PRJ-106 (a project name that fits several projects, #1333), PRS-104 (a tsconfig.json that cannot be read, #1077), PRS-105 (a file read as Windows-1252, ADR 0214), CFG-110, CFG-111, CFG-112 and CFG-113 (agents write layers and rules, ADR 0188), PRJ-107, PRJ-108, PRJ-109, PRJ-110, PRJ-111 and PRJ-113 (main project with sub projects, ADR 0256), PRJ-112 (take over the project file of a repository, ADR 0255), PRJ-305 (not all projects removed, ADR 0256), CFG-114 (a bridge rule of a main project that names no sub project of it, ADR 0256), EDT-201, EDT-202, EDT-401 and EDT-501 (keys and pairing of editors, ADR 0261), RES-602 (compilation database of a C or C++ project refused, ADR 0186), EDT-101 and EDT-203 (path and file of an editor call, ADR 0261), CMP-403 and CMP-404 (base of the change chosen by tag, branch or commit, ADR 0263), PRJ-114 (settings of the Git history, ADR 0263), PRJ-115 and PRJ-116 (reading the Git history, ADR 0263), PRJ-117 and PRJ-118 (path of the commits of a file, ticket of the Git history, ADR 0263), PRJ-119 (ticket patterns and link template of the Git history, ADR 0263), INS-106 (instruction for all sub projects without a main project, ADR 0269), PRJ-120 (the newest snapshot cannot be deleted, ADR 0272).
=======
    // MCP-202 and MCP-203 (WP-26), AUTH-401 (WP-59), CLI-102 (WP-33), API-403, API-601, APP-202 and APP-601 (WP-42), SEC-202 and CLI-103 (WP-73), EXP-201 (WP-75), PRJ-303 (cancelling a scan, #168), RES-101, RES-302 and RES-501 (SCIP import, ADR 0033), RES-303 (symbols created by level 2, ADR 0055), RES-201, RES-502, RES-503, RES-504, RES-601, SEC-301 and SEC-403 (indexer runner, ADR 0033), API-502 and API-503 (server limits, #88), PRJ-501 (parallel scans, #125), CHK-106 (parameter limit, ADR 0048), APP-602 (embedded language packs, #327), CFG-104 (layers written from the UI, ADR 0065), APP-603 (tray start, ADR 0067), ANN-101, ANN-102, ANN-103, ANN-104, ANN-105, ANN-201, ANN-202 and ANN-301 (annotations and alerts, ADR 0068), CFG-105, APP-604 and API-504 (level 2 switch, ADR 0071), PRJ-502 (scan report, ADR 0072), PRS-102 (a source file that cannot be read is left out of the scan, #621), RES-304 (candidate limit, ADR 0084), PRJ-503 (memory limit of a scan, ADR 0087), EXP-501 and EXP-502 (one export per project, size limit, ADR 0090), PRJ-102 (display name of a project), PRJ-103 (scope of a project, ADR 0102), CHK-107 (architecture rules, ADR 0104), CMP-101, CMP-201 and CMP-301 (scan comparison, ADR 0097), APP-605 (open the project file, ADR 0111), CFG-106 (project file changed while it was edited, #811), APP-606 and APP-607 (log folder and log file, ADR 0115), PRJ-304 (one convention check per project, ADR 0116), PRS-103 (files with syntax errors, #713), JOB-101 (stop a scan of another program, ADR 0120), JOB-102 (cancel statistics or export, ADR 0131), PRJ-504 (no language with a level 2, ADR 0128), CFG-107 (a bridge rule that links too many places, ADR 0126), STO-502 (not enough room to shrink the project file, ADR 0133), PRJ-104 (number of kept scans, ADR 0133), PRJ-105 (number of last scans, ADR 0155), MCP-204 (MCP switched off, ADR 0131), CFG-108 (baseline of known findings, ADR 0142), INS-101, INS-102, INS-103, INS-104, INS-201, INS-301, INS-401, INS-501 and INS-502 (instructions for agents, ADR 0153), CMP-401 and CMP-402 (two symbols side by side, ADR 0154), XPL-201, XPL-202, XPL-203, XPL-301 and XPL-501 (explanation of code, ADR 0158), XPL-401, XPL-402, XPL-403, XPL-404, XPL-502, XPL-601, XPL-602 and XPL-603 (AI explanation, ADR 0187), XPL-604 (too many AI requests at once, ADR 0199), XPL-204 and XPL-503 (AI code review, ADR 0257), RES-305 (too little material for a level 2 verdict, ADR 0170), CFG-109 (layers as an inline array, #487), PRJ-106 (a project name that fits several projects, #1333), PRS-104 (a tsconfig.json that cannot be read, #1077), PRS-105 (a file read as Windows-1252, ADR 0214), CFG-110, CFG-111, CFG-112 and CFG-113 (agents write layers and rules, ADR 0188), PRJ-107, PRJ-108, PRJ-109, PRJ-110, PRJ-111 and PRJ-113 (main project with sub projects, ADR 0256), PRJ-112 (take over the project file of a repository, ADR 0255), PRJ-305 (not all projects removed, ADR 0256), CFG-114 (a bridge rule of a main project that names no sub project of it, ADR 0256), EDT-201, EDT-202, EDT-401 and EDT-501 (keys and pairing of editors, ADR 0261), RES-602 (compilation database of a C or C++ project refused, ADR 0186), EDT-101 and EDT-203 (path and file of an editor call, ADR 0261), CMP-403 and CMP-404 (base of the change chosen by tag, branch or commit, ADR 0263), PRJ-114 (settings of the Git history, ADR 0263), PRJ-115 and PRJ-116 (reading the Git history, ADR 0263), PRJ-117 and PRJ-118 (path of the commits of a file, ticket of the Git history, ADR 0263), PRJ-119 (ticket patterns and link template of the Git history, ADR 0263), INS-106 (instruction for all sub projects without a main project, ADR 0269), APP-608 (start with the login, ADR 0271).
>>>>>>> origin/main
    assert_eq!(ErrorCode::ALL.len(), 186);
    assert_eq!(Group::ALL.len(), 24);
}

struct Sample;

impl Coded for Sample {
    fn code(&self) -> ErrorCode {
        ErrorCode::UnexpectedInternalError
    }
}

#[test]
fn coded_trait_returns_the_code() {
    assert_eq!(Sample.code().id(), "APP-901");
}
