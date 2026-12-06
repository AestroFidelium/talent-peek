//! A writer of MPQ archives, written from the format description independently of
//! `hots_live::format::mpq`, so the reader is checked against something it did not make.

use std::io::Write;

use bolero::{Driver, TypeGenerator, ValueGenerator};

const HEADER_SIZE: usize = 32;
const FLAG_COMPRESSED: u32 = 0x0000_0200;
const FLAG_SINGLE_UNIT: u32 = 0x0100_0000;
const FLAG_EXISTS: u32 = 0x8000_0000;
const EMPTY_SLOT: u32 = 0xFFFF_FFFF;

/// How a file is stored.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum Storage {
    /// As is, without the compressed flag.
    Plain,
    /// bzip2-compressed behind its method byte (0x10).
    Bzip2,
    /// Flagged compressed, but kept as is because compressing did not make it smaller:
    /// the stored size equals the file size.
    Incompressible,
}

/// One file of an archive.
#[derive(Debug, Clone)]
pub(crate) struct File {
    pub(crate) name: String,
    pub(crate) contents: Vec<u8>,
    pub(crate) storage: Storage,
}

/// Archives with up to six files, named uniquely by construction.
#[derive(Debug, Clone)]
pub(crate) struct ArchiveScenario {
    /// Bytes before the archive header, as a `.StormSave` has its user data there.
    pub(crate) prefix: Vec<u8>,
    pub(crate) files: Vec<File>,
    /// Hash table slots beyond the files: free slots end a probe.
    pub(crate) spare_slots: usize,
}

impl TypeGenerator for ArchiveScenario {
    fn generate<D: Driver>(driver: &mut D) -> Option<Self> {
        let prefix = bytes(driver, 0..=600)?;
        let files = (0..(0usize..=6).generate(driver)?)
            .map(|index| {
                Some(File {
                    // Names in the shape of the save's, some long enough to need a
                    // second hash slot probe now and then.
                    name: format!(
                        "save.ioSync{index}{}",
                        ".x".repeat((0usize..4).generate(driver)?)
                    ),
                    contents: bytes(driver, 0..=300)?,
                    storage: driver.produce()?,
                })
            })
            .collect::<Option<_>>()?;
        Some(Self {
            prefix,
            files,
            spare_slots: (1usize..=5).generate(driver)?,
        })
    }
}

fn bytes<D: Driver>(driver: &mut D, len: std::ops::RangeInclusive<usize>) -> Option<Vec<u8>> {
    // Runs of one byte too, so bzip2 has something to compress.
    if driver.produce::<bool>()? {
        let len = len.generate(driver)?;
        Some(vec![driver.produce::<u8>()?; len])
    } else {
        bolero::produce::<Vec<u8>>()
            .with()
            .len(len)
            .generate(driver)
    }
}

impl ArchiveScenario {
    /// The archive's bytes.
    pub(crate) fn write(&self) -> Vec<u8> {
        self.build(None)
    }

    /// The archive's bytes with every file's block flags set to `flags`: a packing
    /// the reader does not support.
    pub(crate) fn write_flagged(&self, flags: u32) -> Vec<u8> {
        self.build(Some(flags))
    }

    fn build(&self, flags_override: Option<u32>) -> Vec<u8> {
        let slots = self.files.len() + self.spare_slots;
        let mut data = Vec::new();
        let mut blocks = Vec::new();
        for file in &self.files {
            let (stored, flags) = match file.storage {
                Storage::Plain => (file.contents.clone(), FLAG_EXISTS | FLAG_SINGLE_UNIT),
                Storage::Bzip2 => {
                    let mut stored = vec![0x10];
                    let mut encoder =
                        bzip2::write::BzEncoder::new(&mut stored, bzip2::Compression::fast());
                    encoder.write_all(&file.contents).unwrap();
                    encoder.finish().unwrap();
                    // As the game's writer does: data that compressing did not make
                    // smaller is stored as is, still flagged.
                    if stored.len() >= file.contents.len() {
                        stored.clone_from(&file.contents);
                    }
                    (stored, FLAG_EXISTS | FLAG_SINGLE_UNIT | FLAG_COMPRESSED)
                }
                Storage::Incompressible => (
                    file.contents.clone(),
                    FLAG_EXISTS | FLAG_SINGLE_UNIT | FLAG_COMPRESSED,
                ),
            };
            blocks.push([
                u32(HEADER_SIZE + data.len()),
                u32(stored.len()),
                u32(file.contents.len()),
                flags_override.unwrap_or(flags),
            ]);
            data.extend(stored);
        }

        let mut hash_table = vec![[EMPTY_SLOT; 4]; slots];
        for (index, file) in self.files.iter().enumerate() {
            let mut slot = usize::try_from(hash(&file.name, 0)).unwrap() % slots;
            while hash_table[slot][3] != EMPTY_SLOT {
                slot = (slot + 1) % slots;
            }
            hash_table[slot] = [hash(&file.name, 1), hash(&file.name, 2), 0, u32(index)];
        }

        let hash_table_offset = HEADER_SIZE + data.len();
        let block_table_offset = hash_table_offset + slots * 16;
        let mut out = self.prefix.clone();
        out.extend(b"MPQ\x1a");
        for field in [
            u32(HEADER_SIZE),
            u32(block_table_offset + blocks.len() * 16),
            0, // format version 0, sector size shift 0
            u32(hash_table_offset),
            u32(block_table_offset),
            u32(slots),
            u32(blocks.len()),
        ] {
            out.extend(field.to_le_bytes());
        }
        out.extend(data);
        out.extend(encrypt(hash_table.concat(), hash("(hash table)", 3)));
        out.extend(encrypt(blocks.concat(), hash("(block table)", 3)));
        out
    }
}

fn u32(n: usize) -> u32 {
    u32::try_from(n).unwrap()
}

fn crypt_table() -> Vec<u32> {
    let mut table = vec![0; 0x500];
    let mut seed: u32 = 0x0010_0001;
    for index in 0..0x100 {
        for round in 0..5 {
            seed = (seed * 125 + 3) % 0x2A_AAAB;
            let high = (seed & 0xFFFF) << 16;
            seed = (seed * 125 + 3) % 0x2A_AAAB;
            table[index + round * 0x100] = high | (seed & 0xFFFF);
        }
    }
    table
}

/// The MPQ string hash of kind `kind` (0: table offset, 1 and 2: name checks, 3: key).
pub(crate) fn hash(name: &str, kind: usize) -> u32 {
    let table = crypt_table();
    let (mut seed1, mut seed2) = (0x7FED_7FED_u32, 0xEEEE_EEEE_u32);
    for byte in name.to_ascii_uppercase().bytes() {
        seed1 = table[kind * 0x100 + usize::from(byte)] ^ seed1.wrapping_add(seed2);
        seed2 = u32::from(byte)
            .wrapping_add(seed1)
            .wrapping_add(seed2)
            .wrapping_add(seed2 << 5)
            .wrapping_add(3);
    }
    seed1
}

fn encrypt(words: Vec<u32>, key: u32) -> Vec<u8> {
    let table = crypt_table();
    let (mut seed1, mut seed2) = (key, 0xEEEE_EEEE_u32);
    let mut out = Vec::with_capacity(words.len() * 4);
    for word in words {
        seed2 = seed2.wrapping_add(table[0x400 + (seed1 & 0xFF) as usize]);
        out.extend((word ^ seed1.wrapping_add(seed2)).to_le_bytes());
        seed1 = ((!seed1) << 0x15).wrapping_add(0x1111_1111) | (seed1 >> 0x0B);
        seed2 = word
            .wrapping_add(seed2)
            .wrapping_add(seed2 << 5)
            .wrapping_add(3);
    }
    out
}
