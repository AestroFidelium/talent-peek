//! `replay.server.battlelobby` files built from named players, in the shape the game
//! writes them (checked against real files by the corpus tests).

use bolero::{Driver, TypeGenerator, ValueGenerator};

/// Letters a BattleTag name may hold: ASCII, Cyrillic and accented, as on the EU server.
const NAME_CHARS: &[char] = &[
    'a', 'B', 'c', 'X', 'y', 'z', '0', '7', 'Б', 'у', 'л', 'о', 'ч', 'к', 'ö', 'É', '조',
];
const CLAN_CHARS: &[char] = &['A', 'Q', 'Z', '1', '9', 'k'];

/// A player as the lobby lists them.
#[derive(Debug, Clone)]
pub(crate) struct LobbyEntry {
    pub(crate) name: String,
    pub(crate) number: u32,
    pub(crate) clan: Option<String>,
    /// The number of the `T:<id>#<n>` string that comes before the BattleTag.
    pub(crate) toon_id: u64,
    /// Bytes between that string and the BattleTag's length byte.
    pub(crate) gap: usize,
}

impl TypeGenerator for LobbyEntry {
    fn generate<D: Driver>(driver: &mut D) -> Option<Self> {
        Some(Self {
            name: text(driver, NAME_CHARS, 1..=12)?,
            number: (1u32..=99_999).generate(driver)?,
            clan: if driver.produce::<bool>()? {
                Some(text(driver, CLAN_CHARS, 2..=4)?)
            } else {
                None
            },
            toon_id: (1u64..=4_000_000_000).generate(driver)?,
            gap: (0usize..=40).generate(driver)?,
        })
    }
}

fn text<D: Driver>(
    driver: &mut D,
    alphabet: &[char],
    len: std::ops::RangeInclusive<usize>,
) -> Option<String> {
    (0..len.generate(driver)?)
        .map(|_| alphabet.get((0..alphabet.len()).generate(driver)?).copied())
        .collect()
}

impl LobbyEntry {
    /// The string the lobby stores: `[clanǂ]name#number`.
    pub(crate) fn stored(&self) -> String {
        let clan = self.clan.as_deref().map(|clan| format!("{clan}\u{1C2}"));
        format!("{}{}#{}", clan.unwrap_or_default(), self.name, self.number)
    }
}

/// A lobby file: filler, then the players in slot order.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct LobbyScenario {
    #[generator(bolero::produce::<Vec<LobbyEntry>>().with().len(1usize..=12))]
    pub(crate) players: Vec<LobbyEntry>,
    /// Bytes before the first player, standing for the rest of the file.
    #[generator(0usize..=300)]
    pub(crate) lead: usize,
}

impl LobbyScenario {
    /// The file's bytes.
    pub(crate) fn write(&self) -> Vec<u8> {
        // Filler and gaps are bytes no string can start with: a length byte below 3, or
        // bytes outside ASCII, so the only strings in the file are the ones placed.
        let mut out: Vec<u8> = (0..self.lead)
            .map(|i| [0x00, 0x01, 0x02, 0xC3, 0xFF][i % 5])
            .collect();
        for player in &self.players {
            out.extend(format!("T:{}#{}\0", player.toon_id, player.number % 1000).as_bytes());
            out.extend((0..player.gap).map(|i| [0x01, 0x00, 0x02][i % 3]));
            let stored = player.stored();
            out.push(u8::try_from(stored.len()).unwrap());
            out.extend(stored.as_bytes());
            out.extend([0x00, 0x00, 0x02, 0x01]);
        }
        out
    }
}
