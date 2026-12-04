//! Reads the one file that `cp container:path -` writes as a tar stream. Nothing else is read:
//! a stream that is not one regular file, or whose file is larger than the limit, ends the call.

use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::path::Path;

use codeskimr_application::ports::EngineFailure;

use crate::consts::{
    BAD_STREAM_TEXT, TAR_BLOCK, TAR_RADIX, TAR_REGULAR_FLAGS, TAR_SIZE_FIELD, TAR_TYPE_OFFSET,
};

fn bad() -> EngineFailure {
    EngineFailure::Failed(BAD_STREAM_TEXT.to_owned())
}

/// The size in the header of the first tar entry, which must be a regular file.
fn header_size(header: &[u8]) -> Option<u64> {
    let kind = *header.get(TAR_TYPE_OFFSET)?;
    if !TAR_REGULAR_FLAGS.contains(&kind) {
        return None;
    }
    let field = header.get(TAR_SIZE_FIELD.0..TAR_SIZE_FIELD.1)?;
    let text = std::str::from_utf8(field).ok()?;
    u64::from_str_radix(
        text.trim_matches(|c: char| c == '\0' || c == ' '),
        TAR_RADIX,
    )
    .ok()
}

/// Writes the file of the stream to `to`, which is created anew and never reached through a
/// link, and removes it again if anything goes wrong.
///
/// # Errors
/// [`EngineFailure::TooLarge`] if the file is larger than `max_bytes` (nothing is left at `to`),
/// [`EngineFailure::Failed`] if the stream is not one regular file or cannot be written.
pub fn read_single_file<R: Read>(
    mut stream: R,
    to: &Path,
    max_bytes: u64,
) -> Result<(), EngineFailure> {
    let mut header = [u8::default(); TAR_BLOCK];
    stream.read_exact(&mut header).map_err(|_| bad())?;
    let size = header_size(&header).ok_or_else(bad)?;
    if size > max_bytes {
        return Err(EngineFailure::TooLarge);
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(to)
        .map_err(|_| bad())?;
    let copied = std::io::copy(&mut stream.take(size), &mut file).and_then(|n| {
        file.flush()?;
        Ok(n)
    });
    if copied.is_ok_and(|n| n == size) {
        Ok(())
    } else {
        drop(file);
        let _removed = std::fs::remove_file(to);
        Err(bad())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(kind: u8, size: usize, content: &[u8]) -> Vec<u8> {
        let mut block = vec![0_u8; TAR_BLOCK];
        let field = format!("{size:011o}");
        block[TAR_SIZE_FIELD.0..TAR_SIZE_FIELD.0 + field.len()].copy_from_slice(field.as_bytes());
        block[TAR_TYPE_OFFSET] = kind;
        block.extend_from_slice(content);
        block
    }

    #[test]
    fn a_regular_file_is_written_anew() {
        let dir = tempfile::tempdir().unwrap();
        let to = dir.path().join("index.scip");
        read_single_file(entry(b'0', 5, b"hello").as_slice(), &to, 100).unwrap();
        assert_eq!(std::fs::read(&to).unwrap(), b"hello");
        let again = read_single_file(entry(b'0', 5, b"hello").as_slice(), &to, 100);
        assert!(again.is_err(), "an existing file is never overwritten");
    }

    #[test]
    fn a_larger_file_leaves_nothing_behind() {
        let dir = tempfile::tempdir().unwrap();
        let to = dir.path().join("index.scip");
        let result = read_single_file(entry(b'0', 5, b"hello").as_slice(), &to, 4);
        assert_eq!(result, Err(EngineFailure::TooLarge));
        assert!(!to.exists());
    }

    #[test]
    fn a_folder_a_link_a_short_stream_or_a_cut_file_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let to = dir.path().join("index.scip");
        for stream in [
            entry(b'5', 0, b""),
            entry(b'2', 0, b""),
            vec![0_u8; 10],
            entry(b'0', 5, b"he"),
        ] {
            assert!(read_single_file(stream.as_slice(), &to, 100).is_err());
            assert!(!to.exists());
        }
    }
}
