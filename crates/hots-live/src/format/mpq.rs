//! A read-only MPQ archive reader, just enough for the archives Heroes of the Storm
//! writes: a `.StormReplay` and the rejoin `.StormSave`. Their files are single-unit
//! and either stored as is or bzip2-compressed, so only that path is implemented.

use std::io::Read;

const MAGIC: &[u8; 4] = b"MPQ\x1a";
const HEADER_SIZE: usize = 32;
const ENTRY_SIZE: usize = 16;
/// A hash table slot that was never used: a probe for a name ends there.
const EMPTY_SLOT: u32 = 0xFFFF_FFFF;

const FLAG_IMPLODED: u32 = 0x0000_0100;
const FLAG_COMPRESSED: u32 = 0x0000_0200;
const FLAG_ENCRYPTED: u32 = 0x0001_0000;
const FLAG_SINGLE_UNIT: u32 = 0x0100_0000;

/// The compression method byte in front of bzip2 data.
const METHOD_BZIP2: u8 = 0x10;

/// The kinds of the MPQ string hash, each a row of the crypt table.
#[derive(Debug, Clone, Copy)]
enum HashKind {
    /// Where a name's probe starts in the hash table.
    TableOffset = 0,
    /// The two checks a hash table slot stores to recognise a name.
    NameA = 1,
    NameB = 2,
    /// The key a table is encrypted with.
    Key = 3,
}

/// Row `HashKind` of the table, then the row the decryption walks (4).
const CRYPT_TABLE: [[u32; 256]; 5] = crypt_table();

#[expect(
    clippy::indexing_slicing,
    reason = "const fn, where `get_mut` is unavailable; the loops stay inside the array"
)]
const fn crypt_table() -> [[u32; 256]; 5] {
    let mut table = [[0; 256]; 5];
    let mut seed: u32 = 0x0010_0001;
    let mut index = 0;
    while index < 256 {
        let mut row = 0;
        while row < 5 {
            seed = (seed * 125 + 3) % 0x2A_AAAB;
            let high = (seed & 0xFFFF) << 16;
            seed = (seed * 125 + 3) % 0x2A_AAAB;
            table[row][index] = high | (seed & 0xFFFF);
            row += 1;
        }
        index += 1;
    }
    table
}

#[expect(
    clippy::indexing_slicing,
    reason = "a row is below 5 and a byte below 256 by their types"
)]
fn crypt(row: usize, byte: u8) -> u32 {
    CRYPT_TABLE[row % 5][usize::from(byte)]
}

fn hash(name: &str, kind: HashKind) -> u32 {
    let (mut seed1, mut seed2) = (0x7FED_7FED_u32, 0xEEEE_EEEE_u32);
    for byte in name.bytes().map(|b| b.to_ascii_uppercase()) {
        seed1 = crypt(kind as usize, byte) ^ seed1.wrapping_add(seed2);
        seed2 = u32::from(byte)
            .wrapping_add(seed1)
            .wrapping_add(seed2)
            .wrapping_add(seed2 << 5)
            .wrapping_add(3);
    }
    seed1
}

/// Decrypts a table into little-endian words.
fn decrypt(data: &[u8], key: u32) -> impl Iterator<Item = u32> {
    let (mut seed1, mut seed2) = (key, 0xEEEE_EEEE_u32);
    data.as_chunks::<4>().0.iter().map(move |&bytes| {
        // Only the low byte of seed1 picks the entry.
        seed2 = seed2.wrapping_add(crypt(4, seed1.to_le_bytes()[0]));
        let word = u32::from_le_bytes(bytes) ^ seed1.wrapping_add(seed2);
        seed1 = ((!seed1) << 0x15).wrapping_add(0x1111_1111) | (seed1 >> 0x0B);
        seed2 = word
            .wrapping_add(seed2)
            .wrapping_add(seed2 << 5)
            .wrapping_add(3);
        word
    })
}

/// Why an archive or a file in it could not be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MpqError {
    /// There is no archive header in the bytes.
    #[error("not an MPQ archive: no header")]
    NoHeader,
    /// The bytes end inside a part of the archive.
    #[error("the archive ends inside its {0}")]
    Truncated(&'static str),
    /// The hash table has no slots, so no file can be found.
    #[error("the archive has an empty hash table")]
    EmptyHashTable,
    /// The archive has no file of this name.
    #[error("no file {0:?} in the archive")]
    NotFound(Box<str>),
    /// The file is stored in a way this reader does not implement.
    #[error("{name}: unsupported storage (flags {flags:#010x}, method {method:#04x})")]
    Unsupported {
        /// The file.
        name: Box<str>,
        /// Its block table flags.
        flags: u32,
        /// Its compression method byte, 0 when it has none.
        method: u8,
    },
    /// The file's data does not decode to the size the archive gives for it.
    #[error("{0}: the file's data is corrupt")]
    Corrupt(Box<str>),
}

#[derive(Debug, Clone, Copy)]
struct Slot {
    name_a: u32,
    name_b: u32,
    block: u32,
}

#[derive(Debug, Clone, Copy)]
struct Block {
    offset: usize,
    stored_size: usize,
    file_size: usize,
    flags: u32,
}

/// An opened archive.
///
/// ```no_run
/// use hots_live::format::mpq::Archive;
///
/// let save = std::fs::read("0x1A5167E6.StormSave")?;
/// let stats = Archive::open(save)?.read_file("save.ioSync22")?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct Archive {
    data: Vec<u8>,
    slots: Box<[Slot]>,
    blocks: Box<[Block]>,
}

impl Archive {
    /// Opens the archive in `data`, which may have other bytes before it.
    ///
    /// # Errors
    ///
    /// When there is no archive in `data` or its tables run past its end.
    pub fn open(data: Vec<u8>) -> Result<Self, MpqError> {
        let base = data
            .windows(MAGIC.len())
            .position(|window| window == MAGIC)
            .ok_or(MpqError::NoHeader)?;
        let header = data
            .get(base..)
            .and_then(|rest| rest.first_chunk::<HEADER_SIZE>())
            .ok_or(MpqError::Truncated("header"))?;
        let word = |at: usize| {
            header
                .get(at..)
                .and_then(<[u8]>::first_chunk::<4>)
                .map_or(0, |bytes| u32::from_le_bytes(*bytes))
        };
        let offset =
            |at: usize| base.saturating_add(usize::try_from(word(at)).unwrap_or(usize::MAX));
        let (hash_offset, block_offset) = (offset(16), offset(20));
        let (slot_count, block_count) = (word(24), word(28));
        if slot_count == 0 {
            return Err(MpqError::EmptyHashTable);
        }

        let slot_words: Vec<u32> = decrypt(
            table(&data, hash_offset, slot_count).ok_or(MpqError::Truncated("hash table"))?,
            hash("(hash table)", HashKind::Key),
        )
        .collect();
        let slots = slot_words
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&[name_a, name_b, _locale, block]| Slot {
                name_a,
                name_b,
                block,
            })
            .collect();

        let block_words: Vec<u32> = decrypt(
            table(&data, block_offset, block_count).ok_or(MpqError::Truncated("block table"))?,
            hash("(block table)", HashKind::Key),
        )
        .collect();
        let size = |word: u32| usize::try_from(word).unwrap_or(usize::MAX);
        let blocks = block_words
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&[offset, stored_size, file_size, flags]| Block {
                offset: base.saturating_add(size(offset)),
                stored_size: size(stored_size),
                file_size: size(file_size),
                flags,
            })
            .collect();

        Ok(Self {
            data,
            slots,
            blocks,
        })
    }

    /// The contents of the file `name` (matched without regard to ASCII case).
    ///
    /// # Errors
    ///
    /// When the archive has no such file, stores it in a way this reader does not
    /// implement, or its data is corrupt.
    pub fn read_file(&self, name: &str) -> Result<Vec<u8>, MpqError> {
        let block = self
            .find(name)
            .ok_or_else(|| MpqError::NotFound(name.into()))?;
        let stored = self
            .data
            .get(block.offset..)
            .and_then(|rest| rest.get(..block.stored_size))
            .ok_or_else(|| MpqError::Corrupt(name.into()))?;
        let unsupported = |method| MpqError::Unsupported {
            name: name.into(),
            flags: block.flags,
            method,
        };
        if block.flags & FLAG_SINGLE_UNIT == 0 || block.flags & FLAG_ENCRYPTED != 0 {
            return Err(unsupported(0));
        }
        // A file that compressing did not make smaller is stored as is, flag or not.
        let compressed = block.flags & (FLAG_COMPRESSED | FLAG_IMPLODED) != 0
            && block.stored_size < block.file_size;
        let contents = if compressed {
            match stored.split_first() {
                Some((&METHOD_BZIP2, payload)) => inflate(payload, block.file_size),
                Some((&method, _)) => return Err(unsupported(method)),
                None => None,
            }
        } else {
            Some(stored.to_vec())
        };
        contents
            .filter(|contents| contents.len() == block.file_size)
            .ok_or_else(|| MpqError::Corrupt(name.into()))
    }

    fn find(&self, name: &str) -> Option<Block> {
        let (name_a, name_b) = (hash(name, HashKind::NameA), hash(name, HashKind::NameB));
        let start = usize::try_from(hash(name, HashKind::TableOffset)).ok()? % self.slots.len();
        // Open addressing: probe from the name's slot until a never-used slot.
        let probe = self
            .slots
            .iter()
            .skip(start)
            .chain(self.slots.iter().take(start));
        for slot in probe {
            if slot.block == EMPTY_SLOT {
                return None;
            }
            if slot.name_a == name_a && slot.name_b == name_b {
                return self.blocks.get(usize::try_from(slot.block).ok()?).copied();
            }
        }
        None
    }
}

/// `count` table entries at `offset`.
fn table(data: &[u8], offset: usize, count: u32) -> Option<&[u8]> {
    let len = usize::try_from(count).ok()?.checked_mul(ENTRY_SIZE)?;
    data.get(offset..)?.get(..len)
}

/// Inflates bzip2 data that should hold `size` bytes; `None` when it does not decode.
/// Reads at most one byte past `size`, so a corrupt length cannot run it away.
fn inflate(payload: &[u8], size: usize) -> Option<Vec<u8>> {
    let mut contents = Vec::new();
    let limit = u64::try_from(size).ok()?.saturating_add(1);
    bzip2::read::BzDecoder::new(payload)
        .take(limit)
        .read_to_end(&mut contents)
        .ok()?;
    Some(contents)
}
