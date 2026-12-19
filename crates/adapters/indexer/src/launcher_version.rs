//! The version of a tool whose `--version` names only a development build.
//!
//! A launcher made by `cs bootstrap --standalone` (scip-java) prints `0.0.0-SNAPSHOT` whatever
//! it contains. The jars inside it carry the real version in their names (`scip-java-0.14.2.jar`),
//! and the launcher is a zip file, so the version is read from the names of its entries. Nothing
//! of the file is run, and only its central directory is read, up to a fixed size.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use codeskimr_application::ports::ToolVersion;

use crate::consts::{
    JAR_NAME_JOINER, JAR_SUFFIX, NO_EXTENSION, ZIP_COMMENT_LEN_AT, ZIP_END_RECORD_LEN,
    ZIP_END_SEARCH_BYTES, ZIP_END_SIGNATURE, ZIP_END_SIZE_AT, ZIP_ENTRY_HEAD_LEN,
    ZIP_ENTRY_SIGNATURE, ZIP_EXTRA_LEN_AT, ZIP_MAX_DIRECTORY_BYTES, ZIP_NAME_LEN_AT,
    ZIP_PATH_SEPARATOR, ZIP_SIGNATURE_LEN,
};

/// The version in the name of a jar `<program>-<version>.jar` inside the launcher that belongs to
/// `found`: the file next to a batch file (`scip-java.bat` starts `scip-java`), else `found`
/// itself. `None` if there is no such launcher or no such jar.
#[must_use]
pub fn jar_version(found: &Path, program: &str) -> Option<ToolVersion> {
    let prefix = [program, JAR_NAME_JOINER].concat();
    let launcher = found.with_extension(NO_EXTENSION);
    entry_names(&launcher)
        .or_else(|| entry_names(found))?
        .iter()
        .find_map(|name| version_of_jar(name, &prefix))
}

/// The version of a jar entry such as `coursier/bootstrap/launcher/jars/scip-java-0.14.2.jar`.
/// A jar of another name that starts the same (`scip-java-bindings-0.10.0.jar`) is no match.
fn version_of_jar(entry: &str, prefix: &str) -> Option<ToolVersion> {
    let file = entry.rsplit(ZIP_PATH_SEPARATOR).next()?;
    let rest = file.strip_prefix(prefix)?.strip_suffix(JAR_SUFFIX)?;
    if !rest.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    ToolVersion::parse(rest)
}

/// The names of the entries of the zip file at `path`, which may start with a script. The central
/// directory stands directly before the end record, so its place is found from the end record and
/// does not depend on what comes before the archive.
fn entry_names(path: &Path) -> Option<Vec<String>> {
    // Only a regular file: opening a pipe or a device could block.
    if !std::fs::metadata(path).ok()?.is_file() {
        return None;
    }
    let mut file = File::open(path).ok()?;
    let length = file.metadata().ok()?.len();
    let tail_start = length.saturating_sub(ZIP_END_SEARCH_BYTES);
    file.seek(SeekFrom::Start(tail_start)).ok()?;
    let mut tail = Vec::new();
    (&mut file)
        .take(ZIP_END_SEARCH_BYTES)
        .read_to_end(&mut tail)
        .ok()?;
    let end = tail
        .windows(ZIP_SIGNATURE_LEN)
        .rposition(|window| window == ZIP_END_SIGNATURE)?;
    let record = tail.get(end..end.checked_add(ZIP_END_RECORD_LEN)?)?;
    let size = u64::from(u32_at(record, ZIP_END_SIZE_AT)?);
    if size > ZIP_MAX_DIRECTORY_BYTES {
        return None;
    }
    let end_position = tail_start.checked_add(u64::try_from(end).ok()?)?;
    file.seek(SeekFrom::Start(end_position.checked_sub(size)?))
        .ok()?;
    let mut directory = Vec::new();
    (&mut file).take(size).read_to_end(&mut directory).ok()?;
    names_in(&directory)
}

fn names_in(directory: &[u8]) -> Option<Vec<String>> {
    let mut names = Vec::new();
    let mut at = usize::default();
    while let Some(head) = directory.get(at..at.checked_add(ZIP_ENTRY_HEAD_LEN)?) {
        if head.get(..ZIP_SIGNATURE_LEN)? != ZIP_ENTRY_SIGNATURE {
            break;
        }
        let name_len = usize::from(u16_at(head, ZIP_NAME_LEN_AT)?);
        let rest = usize::from(u16_at(head, ZIP_EXTRA_LEN_AT)?)
            .checked_add(usize::from(u16_at(head, ZIP_COMMENT_LEN_AT)?))?;
        let name_at = at.checked_add(ZIP_ENTRY_HEAD_LEN)?;
        let name_end = name_at.checked_add(name_len)?;
        names.push(String::from_utf8_lossy(directory.get(name_at..name_end)?).into_owned());
        at = name_end.checked_add(rest)?;
    }
    Some(names)
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    let field = bytes.get(at..at.checked_add(size_of::<u16>())?)?;
    Some(u16::from_le_bytes(field.try_into().ok()?))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    let field = bytes.get(at..at.checked_add(size_of::<u32>())?)?;
    Some(u32::from_le_bytes(field.try_into().ok()?))
}

/// Builds zip files for the tests of this module and of `tools`.
#[cfg(test)]
pub(crate) mod tests_support {
    use crate::consts::{ZIP_END_SIGNATURE, ZIP_ENTRY_SIGNATURE};

    /// A zip file that holds only a central directory with these entry names.
    pub fn zip_with(names: &[&str]) -> Vec<u8> {
        let mut directory = Vec::new();
        for name in names {
            directory.extend_from_slice(&ZIP_ENTRY_SIGNATURE);
            directory.extend_from_slice(&[0; 24]);
            directory.extend_from_slice(&u16::try_from(name.len()).unwrap().to_le_bytes());
            directory.extend_from_slice(&[0; 16]);
            directory.extend_from_slice(name.as_bytes());
        }
        let mut bytes = directory.clone();
        bytes.extend_from_slice(&ZIP_END_SIGNATURE);
        bytes.extend_from_slice(&[0; 8]);
        bytes.extend_from_slice(&u32::try_from(directory.len()).unwrap().to_le_bytes());
        bytes.extend_from_slice(&[0; 6]);
        bytes
    }
}

#[cfg(test)]
mod tests {
    use super::jar_version;
    use super::tests_support::zip_with;
    use codeskimr_application::ports::ToolVersion;

    /// A launcher: a script, then a zip file with these entry names.
    fn launcher(names: &[&str]) -> Vec<u8> {
        let mut bytes = b"#!/usr/bin/env sh\nexit 0\n".to_vec();
        bytes.extend_from_slice(&zip_with(names));
        bytes
    }

    fn version(text: &str) -> ToolVersion {
        ToolVersion::parse(text).unwrap()
    }

    #[test]
    fn the_version_of_the_tool_jar_is_read_from_the_launcher_next_to_a_batch_file() {
        let folder = tempfile::tempdir().unwrap();
        let names = [
            "META-INF/MANIFEST.MF",
            "coursier/bootstrap/launcher/jars/scip-java-bindings-0.10.0.jar",
            "coursier/bootstrap/launcher/jars/scip-java-0.14.2.jar",
        ];
        std::fs::write(folder.path().join("scip-java"), launcher(&names)).unwrap();
        let batch = folder.path().join("scip-java.bat");
        std::fs::write(&batch, "@echo off\r\n").unwrap();
        assert_eq!(jar_version(&batch, "scip-java"), Some(version("0.14.2")));
        assert_eq!(jar_version(&batch, "other-tool"), None);
    }

    #[test]
    fn a_file_that_is_no_zip_file_or_has_no_such_jar_gives_no_version() {
        let folder = tempfile::tempdir().unwrap();
        let plain = folder.path().join("tool.bat");
        std::fs::write(&plain, "@echo off\r\n").unwrap();
        assert_eq!(jar_version(&plain, "tool"), None);
        std::fs::write(folder.path().join("tool"), launcher(&["jars/x-1.0.0.jar"])).unwrap();
        assert_eq!(jar_version(&plain, "tool"), None);
        assert_eq!(jar_version(&folder.path().join("missing"), "tool"), None);
    }
}
