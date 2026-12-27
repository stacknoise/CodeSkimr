//! A helper of the tests that make a repository with the `git` program (tests only).

use std::path::Path;
use std::process::Command;

const GIT_PROGRAM: &str = "git";
const AUTHOR: [&str; 4] = [
    "-c",
    "user.name=Ada Lovelace",
    "-c",
    "user.email=ada@example.com",
];

/// Runs `git` with `args` in `dir` as a fixed author and fails the test if it fails.
pub(crate) fn git(dir: &Path, args: &[&str]) {
    let status = Command::new(GIT_PROGRAM)
        .current_dir(dir)
        .args(AUTHOR)
        .args(args)
        .status()
        .unwrap();
    assert!(status.success(), "{GIT_PROGRAM} {args:?}");
}

/// A zlib stream that holds `data` in stored blocks (no compression, so no compressor is needed).
fn zlib_stored(data: &[u8]) -> Vec<u8> {
    const MAX_BLOCK: usize = 65_535;
    const ADLER_MOD: u32 = 65_521;
    let mut out = vec![0x78, 0x01];
    let mut blocks = data.chunks(MAX_BLOCK).peekable();
    while let Some(block) = blocks.next() {
        let last = u8::from(blocks.peek().is_none());
        out.push(last);
        let length = u16::try_from(block.len()).unwrap();
        out.extend_from_slice(&length.to_le_bytes());
        out.extend_from_slice(&(!length).to_le_bytes());
        out.extend_from_slice(block);
    }
    let (mut low, mut high) = (1_u32, 0_u32);
    for byte in data {
        low = (low + u32::from(*byte)) % ADLER_MOD;
        high = (high + low) % ADLER_MOD;
    }
    out.extend_from_slice(&((high << 16) | low).to_be_bytes());
    out
}

/// The header of a pack entry: the type and the size of the data, as Git writes them.
fn entry_header(kind: u8, size: usize) -> Vec<u8> {
    let mut size_rest = size >> 4;
    let mut first = (kind << 4) | u8::try_from(size & 0x0f).unwrap();
    let mut out = Vec::new();
    while size_rest > 0 {
        out.push(first | 0x80);
        first = u8::try_from(size_rest & 0x7f).unwrap();
        size_rest >>= 7;
    }
    out.push(first);
    out
}

/// A size as the header of a delta writes it (seven bits at a time, low bits first).
fn delta_size(mut size: usize) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let low = u8::try_from(size & 0x7f).unwrap();
        size >>= 7;
        if size == 0 {
            out.push(low);
            return out;
        }
        out.push(low | 0x80);
    }
}

/// The distance to the base of an offset delta, as Git writes it.
fn base_distance(mut distance: usize) -> Vec<u8> {
    let mut out = vec![u8::try_from(distance & 0x7f).unwrap()];
    distance >>= 7;
    while distance > 0 {
        distance -= 1;
        out.insert(0, 0x80 | u8::try_from(distance & 0x7f).unwrap());
        distance >>= 7;
    }
    out
}

/// Writes a pack with a pack bomb into `dir/.git/objects/pack` and indexes it: a commit whose
/// message is `base_bytes` long, and a small commit that is a delta of it (it keeps the header
/// of the big one and has the message `small`). Returns the id of the small commit.
pub(crate) fn add_pack_bomb(dir: &Path, base_bytes: usize) -> String {
    const HEADER: &str = "tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904\nauthor Ada <ada@example.com> 0 +0000\ncommitter Ada <ada@example.com> 0 +0000\n\n";
    const COMMIT_KIND: u8 = 1;
    const OFS_DELTA_KIND: u8 = 6;
    const SMALL_MESSAGE: &str = "small\n";
    let mut base = HEADER.as_bytes().to_vec();
    base.resize(HEADER.len() + base_bytes, b'x');
    let mut delta = delta_size(base.len());
    delta.extend(delta_size(HEADER.len() + SMALL_MESSAGE.len()));
    // copy the header (offset 0, two size bytes), then insert the message
    delta.push(0x80 | 0x10 | 0x20);
    delta.extend_from_slice(&u16::try_from(HEADER.len()).unwrap().to_le_bytes());
    delta.push(u8::try_from(SMALL_MESSAGE.len()).unwrap());
    delta.extend_from_slice(SMALL_MESSAGE.as_bytes());

    let mut base_entry = entry_header(COMMIT_KIND, base.len());
    base_entry.extend(zlib_stored(&base));
    let mut delta_entry = entry_header(OFS_DELTA_KIND, delta.len());
    delta_entry.extend(base_distance(base_entry.len()));
    delta_entry.extend(zlib_stored(&delta));
    write_pack(dir, "pack-bomb.pack", &[base_entry, delta_entry]);
    object_id("commit", format!("{HEADER}{SMALL_MESSAGE}").as_bytes())
}

/// The id Git gives to a loose object of `kind` with `content`.
fn object_id(kind: &str, content: &[u8]) -> String {
    let mut object = format!("{kind} {}\0", content.len()).into_bytes();
    object.extend_from_slice(content);
    let mut hasher = gix::hash::hasher(gix::hash::Kind::Sha1);
    hasher.update(&object);
    hasher.try_finalize().unwrap().to_hex().to_string()
}

/// Writes a pack from entries that are already encoded (header and zlib stream), with the
/// trailer, into `dir/.git/objects/pack` and indexes it.
fn write_pack(dir: &Path, name: &str, entries: &[Vec<u8>]) {
    let mut pack = b"PACK".to_vec();
    pack.extend_from_slice(&2_u32.to_be_bytes());
    pack.extend_from_slice(&u32::try_from(entries.len()).unwrap().to_be_bytes());
    for entry in entries {
        pack.extend_from_slice(entry);
    }
    let mut hasher = gix::hash::hasher(gix::hash::Kind::Sha1);
    hasher.update(&pack);
    pack.extend_from_slice(hasher.try_finalize().unwrap().as_slice());
    let pack_dir = dir.join(".git/objects/pack");
    std::fs::create_dir_all(&pack_dir).unwrap();
    let pack_file = pack_dir.join(name);
    std::fs::write(&pack_file, pack).unwrap();
    git(dir, &["index-pack", pack_file.to_str().unwrap()]);
}

/// Writes a pack of `links` blobs into `dir/.git/objects/pack`, each a delta of the one before
/// (a base of 100 bytes, every link one byte longer), so the last one lies at the end of a delta
/// chain of `links - 1`. Returns the ids of the first (the base) and of the last blob.
pub(crate) fn add_delta_chain(dir: &Path, links: usize) -> (String, String) {
    const BLOB_KIND: u8 = 3;
    const OFS_DELTA_KIND: u8 = 6;
    const BASE_BYTES: usize = 100;
    let content = |link: usize| {
        let mut text = vec![b'a'; BASE_BYTES];
        text.resize(BASE_BYTES + link, b'b');
        text
    };
    let mut entries: Vec<Vec<u8>> = Vec::new();
    let base = content(0);
    let mut entry = entry_header(BLOB_KIND, base.len());
    entry.extend(zlib_stored(&base));
    entries.push(entry);
    for link in 1..links {
        let before = BASE_BYTES + link - 1;
        let mut delta = delta_size(before);
        delta.extend(delta_size(before + 1));
        // copy all of the base (offset 0, one size byte), then insert one byte
        delta.push(0x80 | 0x10);
        delta.push(u8::try_from(before).unwrap());
        delta.extend_from_slice(&[1, b'b']);
        let mut entry = entry_header(OFS_DELTA_KIND, delta.len());
        entry.extend(base_distance(entries[link - 1].len()));
        entry.extend(zlib_stored(&delta));
        entries.push(entry);
    }
    write_pack(dir, "pack-chain.pack", &entries);
    (
        object_id("blob", &content(0)),
        object_id("blob", &content(links - 1)),
    )
}
