use prybar_io::Reader;
use std::cell::Cell;
use std::ops::Deref;

/// Slack so tiny files still get room for their few names.
const BUDGET_FLOOR: usize = 1 << 16;
/// Decoded bone-frames allowed per input byte. A 4-byte run covers up to
/// 255 frames and a still bone costs nothing, so frames need far more room
/// than records; same cap as `AnimData`.
const POSES_PER_BYTE: usize = 32;

/// Reader plus a work budget for one parse. Tables may legally point at
/// shared data, so a hostile file can nest overlapping tables and turn a
/// small input into a huge IR; every record and name is charged here and
/// the parse fails once it costs more than a few times the input size.
pub struct Source<'a> {
    pub reader: Reader<'a>,
    pub(super) budget: Cell<usize>,
    pub(super) poses: Cell<usize>,
}

impl<'a> Source<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self::with_reader(Reader::new(data))
    }

    /// For files whose byte order is decided by a header probe.
    pub fn with_reader(reader: Reader<'a>) -> Self {
        let poses = reader.len().saturating_mul(POSES_PER_BYTE);
        let budget = reader.len().saturating_mul(4).saturating_add(BUDGET_FLOOR);
        Self {
            reader,
            budget: Cell::new(budget),
            poses: Cell::new(poses.max(BUDGET_FLOOR)),
        }
    }
}

impl<'a> Deref for Source<'a> {
    type Target = Reader<'a>;

    fn deref(&self) -> &Reader<'a> {
        &self.reader
    }
}
