//! Rejoin saves built from named players: `save.details` (who sits in which slot) and
//! `save.ioSync22` (each slot's score record, in the layout the game writes).

use bolero::{Driver, TypeGenerator, ValueGenerator};
use hots_live::player::PlayerId;
use hots_live::save::{PlayerStats, RejoinSave, SavePlayer, Score};
use hots_live::toon::ToonHandle;

use crate::counters_support::PoolScenario;
use crate::ids_support::ToonParts;
use crate::mpq_support::{ArchiveScenario, File, Storage};
use crate::versioned_support::Node;

/// Every save has a record for each of the engine's 16 player slots.
const SLOTS: usize = 16;
/// The 16 bytes in front of every record; the byte at 8 varies between game builds.
const ANCHOR: [u8; 16] = [0, 0, 0, 0x0C, 0, 0, 0, 0, 0xC3, 0, 0, 0, 0x20, 0, 0, 0];
/// The record's stats are this far past its anchor.
const BASE: usize = 104;
/// `"Hero"` as the little-endian four-character code of `replay.details`.
const HERO_PROGRAM: u32 = 0x6F72_6548;

/// One player's totals, as large as a long match makes them.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) struct Totals {
    #[generator(0u32..=400_000)]
    pub(crate) hero_damage: u32,
    #[generator(0u32..=400_000)]
    pub(crate) siege_damage: u32,
    /// In 20.12 fixed point, as the save keeps it.
    #[generator(0u32..=400_000 * 4096)]
    pub(crate) healing_fixed: u32,
    #[generator(0u32..=400_000)]
    pub(crate) damage_taken: u32,
    #[generator(0u32..=60_000)]
    pub(crate) experience: u32,
    #[generator(0u32..=100_000)]
    pub(crate) self_healing: u32,
    pub(crate) score: Tally,
}

/// Kills and deaths; the save keeps them in 20.12 fixed point.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) struct Tally {
    #[generator(0u16..=5)]
    pub(crate) solo_kills: u16,
    #[generator(0u16..=5)]
    pub(crate) assists: u16,
    #[generator(0u16..=5)]
    pub(crate) deaths: u16,
}

impl Tally {
    pub(crate) fn expected(self) -> Score {
        Score {
            solo_kills: self.solo_kills,
            takedowns: self.solo_kills + self.assists,
            deaths: self.deaths,
        }
    }
}

impl Totals {
    pub(crate) fn expected(self) -> PlayerStats {
        PlayerStats {
            hero_damage: self.hero_damage,
            siege_damage: self.siege_damage,
            healing: self.healing_fixed / 4096,
            damage_taken: self.damage_taken,
            experience: self.experience,
            self_healing: self.self_healing,
        }
    }
}

/// A player as a save seats them.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Seated {
    pub(crate) player: PlayerId,
    /// `None`: a computer player.
    pub(crate) toon: Option<ToonHandle>,
    pub(crate) totals: Totals,
}

/// `save.details`: `{0: [players: {0: name, 1: toon, 9: slot}]}`, listed from the
/// `rotation`-th player on, wrapping around.
pub(crate) fn details(seated: &[Seated], rotation: usize) -> Vec<u8> {
    let mut players: Vec<Node> = seated
        .iter()
        .map(|seat| {
            let (program, region, realm, id) = seat.toon.map_or((0, 0, 0, 0), |toon| {
                (HERO_PROGRAM, toon.region(), toon.realm(), toon.id())
            });
            let toon = Node::Struct(vec![
                (0, Node::Vint(i64::from(region))),
                (1, Node::U32(program)),
                (2, Node::Vint(i64::from(realm))),
                (4, Node::Vint(i64::from(id))),
            ]);
            let slot = i64::from(seat.player.get()) - 1;
            Node::Struct(vec![
                (0, Node::Blob(format!("Player{slot}").into_bytes())),
                (1, toon),
                (9, Node::Vint(slot)),
            ])
        })
        .collect();
    let len = players.len().max(1);
    players.rotate_left(rotation % len);
    Node::Struct(vec![(
        0,
        Node::Optional(Some(Box::new(Node::Array(players)))),
    )])
    .to_bytes()
}

/// `save.ioSync22`: a record for every slot, `gaps[slot]` filler bytes after each;
/// slot 0 and the empty ones are zeros. `build` is the anchor byte that varies.
pub(crate) fn scores(seated: &[Seated], gaps: &[usize; SLOTS], build: u8) -> Vec<u8> {
    let mut out = vec![0xEE; 37];
    for (slot, gap) in gaps.iter().enumerate() {
        let totals = seated
            .iter()
            .find(|seat| usize::from(seat.player.get()) == slot)
            .map(|seat| seat.totals);
        let mut record = vec![0; BASE + 200];
        record[..16].copy_from_slice(&ANCHOR);
        record[8] = build;
        if let Some(t) = totals {
            // Little-endian i64 fields, at these offsets from the record's base.
            let Score {
                solo_kills,
                takedowns,
                deaths,
            } = t.score.expected();
            let fixed = |count: u16| u32::from(count) * 4096;
            for (offset, value) in [
                (-88, fixed(takedowns)),
                (-80, fixed(deaths)),
                (-72, t.self_healing),
                (-64, t.healing_fixed),
                (0, t.hero_damage),
                (16, t.siege_damage),
                (56, fixed(solo_kills)),
                (88, t.experience),
                (184, t.damage_taken),
            ] {
                let at = BASE.checked_add_signed(offset).unwrap();
                record[at..at + 8].copy_from_slice(&i64::from(value).to_le_bytes());
            }
        }
        out.extend(record);
        out.extend(std::iter::repeat_n(0xEE, *gap));
    }
    out
}

/// The save of these players, as the game would write it.
pub(crate) fn rejoin_save(seated: &[Seated]) -> RejoinSave {
    RejoinSave::parse(&details(seated, 0), &scores(seated, &[0; SLOTS], 0xC3)).unwrap()
}

/// A seated player of a generated save.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) struct Seat {
    pub(crate) toon: ToonParts,
    pub(crate) totals: Totals,
}

/// A save of a match with its players in slots 0, 1, …; ids 1, 2, ….
#[derive(Debug, Clone)]
pub(crate) struct SaveScenario {
    pub(crate) seats: Vec<Seat>,
    /// Filler bytes after each record: real records are 5 to 18 KB apart.
    pub(crate) gaps: [usize; SLOTS],
    /// The anchor byte that varies between game builds.
    pub(crate) build: u8,
    /// `save.details` lists players from this one on, wrapping around.
    pub(crate) rotation: usize,
    pub(crate) pool: PoolScenario,
}

impl TypeGenerator for SaveScenario {
    fn generate<D: Driver>(driver: &mut D) -> Option<Self> {
        Some(Self {
            seats: bolero::produce::<Vec<Seat>>()
                .with()
                .len(1usize..=10)
                .generate(driver)?,
            gaps: std::array::from_fn(|_| (0usize..=48).generate(driver).unwrap_or_default()),
            build: (0xC0u8..=0xCF).generate(driver)?,
            rotation: driver.produce()?,
            pool: driver.produce()?,
        })
    }
}

impl SaveScenario {
    fn seated(&self) -> Vec<Seated> {
        self.seats
            .iter()
            .zip(1..)
            .map(|(seat, id)| Seated {
                player: PlayerId::new(id).unwrap(),
                toon: Some(ToonHandle::new(
                    seat.toon.region,
                    seat.toon.realm,
                    seat.toon.id,
                )),
                totals: seat.totals,
            })
            .collect()
    }

    pub(crate) fn details(&self) -> Vec<u8> {
        details(&self.seated(), self.rotation)
    }

    pub(crate) fn scores(&self) -> Vec<u8> {
        scores(&self.seated(), &self.gaps, self.build)
    }

    /// The save as the game stores it: an MPQ archive with its files.
    pub(crate) fn archive(&self) -> Vec<u8> {
        ArchiveScenario {
            prefix: b"MPQ\x1b user data".to_vec(),
            files: vec![
                File {
                    name: "save.details".into(),
                    contents: self.details(),
                    storage: Storage::Bzip2,
                },
                File {
                    name: "save.ioSync22".into(),
                    contents: self.scores(),
                    storage: Storage::Bzip2,
                },
                File {
                    name: "save.ioSync34".into(),
                    contents: self.pool.encode(),
                    storage: Storage::Bzip2,
                },
            ],
            spare_slots: 2,
        }
        .write()
    }

    /// The players a correct reader finds.
    pub(crate) fn expected(&self) -> Vec<SavePlayer> {
        self.seated()
            .into_iter()
            .map(|seat| SavePlayer {
                player: seat.player,
                toon: seat.toon,
                stats: seat.totals.expected(),
                score: seat.totals.score.expected(),
            })
            .collect()
    }
}
