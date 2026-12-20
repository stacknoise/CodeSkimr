//! A wrong `[signature]` table makes the pack invalid with `PRS-301` (ADR 0262).

use codeskimr_codes::{Coded, ErrorCode};

use crate::manifest::PackManifest;

/// Reads a pack in a temp folder whose manifest holds `extra` after the required keys.
fn read(extra: &str) -> Result<PackManifest, crate::ParsingError> {
    let dir = tempfile::tempdir().expect("temp dir");
    let pack = dir.path().join("demo");
    std::fs::create_dir(&pack).expect("pack dir");
    let text = format!(
        "id = \"demo\"\ngrammar = \"demo\"\nextensions = [\"d\"]\nseparator = \".\"\n\
         tier = \"full\"\ncomment_nodes = [\"comment\"]\n{extra}"
    );
    std::fs::write(pack.join("language.toml"), text).expect("manifest");
    PackManifest::read(&pack)
}

#[test]
fn a_right_table_reads() {
    let manifest = read("[signature]\ncolon = \"value\"\nstop_marks = [\":=\"]\n").expect("reads");
    assert_eq!(manifest.signature.expect("table").stop_marks, [":="]);
}

#[test]
fn a_wrong_table_is_prs_301() {
    for extra in [
        "[signature]\ncolon = \"anything\"\n",
        "[signature]\nstop_marks = [\"\"]\n",
        "[signature]\nunknown = 1\n",
        "[signature]\nstop_marks = 1\n",
    ] {
        let error = read(extra).expect_err(extra);
        assert_eq!(error.code(), ErrorCode::LanguagePackInvalid, "{extra}");
    }
}
