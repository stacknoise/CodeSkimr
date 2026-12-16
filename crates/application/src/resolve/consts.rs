//! Fixed values of the resolver.

/// The limit of candidates of a place through the bare name when nothing configures it
/// (`scan.max_candidates` in `config/default.toml`).
pub const DEFAULT_MAX_CANDIDATES: usize = 100;

/// After how many occurrences the resolver looks at the cancel token again.
pub const CANCEL_CHECK_INTERVAL: usize = 4096;

/// A character that can be part of a name besides letters and digits.
pub const NAME_JOINER: char = '_';

/// How many occurrences one worker takes at a time in the parallel pass. A block is big enough
/// that taking it costs nothing and small enough that the workers stay evenly busy.
pub const BLOCK_SIZE: usize = 2048;

/// The block a worker takes first.
pub const FIRST_BLOCK: usize = 0;

/// How many blocks a worker takes at a time.
pub const BLOCK_STEP: usize = 1;

/// The fewest threads the resolver works with.
pub const MIN_WORKERS: usize = 1;
