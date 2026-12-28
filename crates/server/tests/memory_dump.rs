//! The canary suite S-02 for the editor key at rest in memory (ADR 0261, security notes): after a
//! pairing the server holds the digest of the key and no copy of the key itself, so a dump of its
//! memory gives out nothing that works.
//!
//! The test reads its own memory (`/proc/self/mem`), which needs no `unsafe`. It looks for every
//! text of the form of a key and compares its digest with the one the catalog holds, so it does
//! not need to keep the key it looks for. A control keeps one key on purpose and must find it.
#![cfg(test)]

mod common;

#[cfg(target_os = "linux")]
mod dump {

    use std::fs::File;
    use std::io::{Read, Seek, SeekFrom};

    use super::common::editors::{Editors, start};
    use codeskimr_application::ports::{EditorKeyStore, EditorKind};
    use codeskimr_server::Pairing;

    const PREFIX: &[u8] = b"cske_";
    const DIGITS: usize = 64;

    /// The readable regions of this process as `(start, end)`.
    fn regions() -> Vec<(u64, u64)> {
        let maps = std::fs::read_to_string("/proc/self/maps").unwrap();
        maps.lines()
            .filter_map(|line| {
                let mut parts = line.split_whitespace();
                let (range, rights) = (parts.next()?, parts.next()?);
                let (from, to) = range.split_once('-')?;
                rights.starts_with('r').then_some((
                    u64::from_str_radix(from, 16).ok()?,
                    u64::from_str_radix(to, 16).ok()?,
                ))
            })
            .collect()
    }

    /// The digests of every text in this process that has the form of an editor key.
    fn key_digests_in_memory() -> Vec<[u8; 32]> {
        let mut memory = File::open("/proc/self/mem").unwrap();
        let mut found = Vec::new();
        for (from, to) in regions() {
            let mut bytes = vec![0_u8; usize::try_from(to - from).unwrap()];
            let read = memory
                .seek(SeekFrom::Start(from))
                .and_then(|_| memory.read(&mut bytes));
            let Ok(length) = read else { continue };
            for window in bytes[..length].windows(PREFIX.len() + DIGITS) {
                let text = &window[PREFIX.len()..];
                let is_key = window.starts_with(PREFIX)
                    && text
                        .iter()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b));
                if is_key {
                    found.push(*blake3::hash(window).as_bytes());
                }
            }
        }
        found
    }

    fn pair(editors: &Editors) -> codeskimr_server::Paired {
        let code = editors.desk.start().unwrap().code.to_string();
        editors
            .desk
            .pair(Pairing {
                code: zeroize::Zeroizing::new(code),
                name: "laptop".to_owned(),
                kind: EditorKind::VsCode,
            })
            .unwrap()
    }

    #[tokio::test]
    async fn a_dump_of_the_memory_holds_no_key_but_the_one_that_was_kept_on_purpose() {
        let editors = start().await;
        // The control: a key that is kept must be found, or the scan looks at nothing.
        let kept = pair(&editors);
        let kept_digest = *blake3::hash(kept.key.as_bytes()).as_bytes();
        // The key under test: handed out once and dropped, as the route does after it answered.
        let dropped = pair(&editors);
        let dropped_digest = *blake3::hash(dropped.key.as_bytes()).as_bytes();
        drop(dropped);
        let digests = key_digests_in_memory();
        assert!(
            digests.contains(&kept_digest),
            "the scan does not see a key that is kept"
        );
        assert!(
            !digests.contains(&dropped_digest),
            "a key that was dropped is still in memory"
        );
        // The catalog holds the digests, and the server answers for them.
        let live = editors.store.live_keys().unwrap();
        assert!(live.iter().any(|key| key.digest == dropped_digest));
    }
}
