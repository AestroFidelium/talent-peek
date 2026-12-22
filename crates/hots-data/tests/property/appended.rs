//! What an ability appends, over any graph of validators, circles among them.

use std::fmt::Write as _;

use bolero::{TypeGenerator, check};
use hots_data::ability::Ability;
use hots_data::data::GameData;
use hots_data::hero::Hero;
use hots_data::palette::Palette;
use hots_data::strings::GameStrings;

const STRINGS: &str = "Button/Name/Spell=Spell
Button/Tooltip/Spell=Casts.
";

/// A talent `Talent0` … `Talent3`; the tree holds the first three.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
struct TalentId(#[generator(0u8..4)] u8);

/// A validator `Validator0` … `Validator5`; the last is not in the data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
struct ValidatorId(#[generator(0u8..6)] u8);

#[derive(Debug, Clone, TypeGenerator)]
enum Validator {
    Picked(TalentId),
    NotPicked(TalentId),
    /// A state of the running match.
    MatchState,
    Any(
        #[generator(bolero::generator::produce::<Vec<ValidatorId>>().with().len(0usize..=3))]
        Vec<ValidatorId>,
    ),
    All(
        #[generator(bolero::generator::produce::<Vec<ValidatorId>>().with().len(0usize..=3))]
        Vec<ValidatorId>,
    ),
}

#[derive(Debug, Clone, TypeGenerator)]
struct AppenderScenario {
    validators: [Validator; 5],
    appender: ValidatorId,
}

impl AppenderScenario {
    fn catalog(&self) -> String {
        let mut entries = String::new();
        for (index, validator) in self.validators.iter().enumerate() {
            let id = format!("Validator{index}");
            let combine = |kind: &str, parts: &[ValidatorId]| {
                let mut entry = format!(r#"<CValidatorCombine id="{id}"><Type value="{kind}"/>"#);
                for ValidatorId(part) in parts {
                    write!(entry, r#"<CombineArray value="Validator{part}"/>"#).unwrap();
                }
                entry + "</CValidatorCombine>"
            };
            let entry = match validator {
                Validator::Picked(TalentId(talent)) => format!(
                    r#"<CValidatorPlayerTalent id="{id}"><Find value="1"/><Value value="Talent{talent}"/></CValidatorPlayerTalent>"#
                ),
                Validator::NotPicked(TalentId(talent)) => format!(
                    r#"<CValidatorPlayerTalent id="{id}"><Value value="Talent{talent}"/></CValidatorPlayerTalent>"#
                ),
                Validator::MatchState => format!(r#"<CValidatorUnitType id="{id}"/>"#),
                Validator::Any(parts) => combine("Or", parts),
                Validator::All(parts) => combine("And", parts),
            };
            writeln!(entries, "{entry}").unwrap();
        }
        for n in 0..4 {
            writeln!(
                entries,
                r#"<CTalent id="Talent{n}"><Face value="Face{n}"/></CTalent>"#
            )
            .unwrap();
        }
        format!(
            r#"<Catalog>
              <CHero id="Caster">
                <TalentTreeArray Talent="Talent0" Tier="1" Column="1"/>
                <TalentTreeArray Talent="Talent1" Tier="1" Column="2"/>
                <TalentTreeArray Talent="Talent2" Tier="1" Column="3"/>
                <HeroAbilArray Button="Spell"><Flags index="ShowInHeroSelect" value="1"/></HeroAbilArray>
              </CHero>
              <CButton id="Spell">
                <Name value="Button/Name/##id##"/>
                <Tooltip value="Button/Tooltip/##id##"/>
                <TooltipAppender Validator="Validator{}" Face="Face0"/>
              </CButton>
              {entries}
            </Catalog>"#,
            self.appender.0
        )
    }

    /// Whether the validator passes when exactly `picked` is picked and the match is in the
    /// state it names; `None` for one that leads back to itself or is not in the data.
    fn passes(&self, ValidatorId(id): ValidatorId, picked: TalentId, depth: u8) -> Option<bool> {
        let depth = depth.checked_sub(1)?;
        let all = |parts: &[ValidatorId]| -> Option<Vec<bool>> {
            parts
                .iter()
                .map(|&part| self.passes(part, picked, depth))
                .collect()
        };
        Some(match self.validators.get(usize::from(id))? {
            Validator::Picked(talent) => *talent == picked,
            Validator::NotPicked(talent) => *talent != picked,
            Validator::MatchState => true,
            Validator::Any(parts) => all(parts)?.into_iter().any(|passes| passes),
            Validator::All(parts) => all(parts)?.into_iter().all(|passes| passes),
        })
    }
}

#[test]
fn a_talent_that_brings_a_text_is_in_the_tree_and_enough_for_it() {
    let strings: GameStrings = STRINGS.parse().unwrap();
    check!()
        .with_type::<AppenderScenario>()
        .for_each(|scenario| {
            let mut data = GameData::default();
            data.add_catalog(&scenario.catalog()).unwrap();
            let hero = Hero::read(&data, "Caster").unwrap();
            let ability = Ability::read(
                &data,
                &strings,
                &Palette::default(),
                &hero,
                &hero.abilities()[0],
            )
            .unwrap();
            let Some(appended) = ability.appended.first() else {
                return;
            };
            assert_eq!(ability.appended.len(), 1);
            for (at, id) in appended.talents.iter().enumerate() {
                assert!(!appended.talents[..at].contains(id), "{id} twice");
                let talent = TalentId(id.strip_prefix("Talent").unwrap().parse().unwrap());
                assert!(talent.0 < 3, "{id} is not in the tree");
                // A circle passes nowhere in the game either: the model gives up on it.
                if let Some(passes) = scenario.passes(scenario.appender, talent, 8) {
                    assert!(passes, "{id} does not bring the text");
                }
            }
            // The appender's button is Talent0's.
            assert_eq!(appended.talents[0], "Talent0");
        });
}
