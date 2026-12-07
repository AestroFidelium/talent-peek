//! The cooldown an ability's tooltip shows, over any cooldown, charges and button.

use bolero::{TypeGenerator, check};
use hots_data::ability::Ability;
use hots_data::data::GameData;
use hots_data::hero::Hero;
use hots_data::palette::Palette;
use hots_data::strings::GameStrings;
use hots_data::tooltip::Run;

const STRINGS: &str = "Button/Name/Spell=Spell
Button/Tooltip/Spell=Casts.
Button/TooltipCooldownOverrideText/Spell=7 seconds
UI/AbilTooltipCooldown=Cooldown: %1 second
UI/AbilTooltipCooldownPlural=Cooldown: %1 seconds
e_gameUIStringCooldownColon=Cooldown:\x20
e_gameUIStringChargeCooldownColon=Charge Cooldown:\x20
";

/// A time in quarter seconds, the steps the data's times come in.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct Quarters(#[generator(0u16..=800)] u16);

impl Quarters {
    fn seconds(self) -> f64 {
        f64::from(self.0) / 4.0
    }
}

#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Charges {
    None,
    Some {
        #[generator(1u8..=5)]
        count_max: u8,
        time: Quarters,
    },
}

/// The button's `TooltipFlags[ShowCooldown]`.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Shown {
    Shown,
    Hidden,
}

/// Whether the button writes its cooldown itself (`TooltipCooldownOverrideText`).
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Written {
    Computed,
    Overridden,
}

#[derive(Debug, Clone, Copy, TypeGenerator)]
struct CooldownScenario {
    cooldown: Quarters,
    charges: Charges,
    shown: Shown,
    written: Written,
}

impl CooldownScenario {
    fn catalog(self) -> String {
        let charge = match self.charges {
            Charges::None => String::new(),
            Charges::Some { count_max, time } => format!(
                r#"<Charge><CountMax value="{count_max}"/><TimeUse value="{}"/></Charge>"#,
                time.seconds()
            ),
        };
        let shown = match self.shown {
            Shown::Shown => "",
            Shown::Hidden => r#"<TooltipFlags index="ShowCooldown" value="0"/>"#,
        };
        let written = match self.written {
            Written::Computed => "",
            Written::Overridden => {
                r#"<TooltipCooldownOverrideText value="Button/TooltipCooldownOverrideText/Spell"/>"#
            }
        };
        format!(
            r#"<Catalog>
              <CHero id="Caster">
                <HeroAbilArray Abil="Spell" Button="Spell">
                  <Flags index="ShowInHeroSelect" value="1"/>
                </HeroAbilArray>
              </CHero>
              <CAbilEffectInstant id="Spell">
                <Cost><Cooldown TimeUse="{}"/>{charge}</Cost>
              </CAbilEffectInstant>
              <CButton id="Spell">
                <Name value="Button/Name/##id##"/>
                <Tooltip value="Button/Tooltip/##id##"/>
                {shown}{written}
              </CButton>
            </Catalog>"#,
            self.cooldown.seconds()
        )
    }

    /// The game's line: the button's own text, else the charges' time when they come
    /// back with time, else the cooldown; nothing for no time or a hidden cooldown.
    fn line(self) -> Option<String> {
        if let Shown::Hidden = self.shown {
            return None;
        }
        if let Written::Overridden = self.written {
            return Some("Cooldown: 7 seconds".to_owned());
        }
        let (time, label) = match self.charges {
            Charges::Some { count_max, time } if time.0 > 0 => (
                time,
                if count_max > 1 {
                    "Charge Cooldown"
                } else {
                    "Cooldown"
                },
            ),
            _ => (self.cooldown, "Cooldown"),
        };
        let plural = if time.0 == 4 { "" } else { "s" };
        (time.0 > 0).then(|| format!("{label}: {} second{plural}", time.seconds()))
    }
}

#[test]
fn the_cooldown_shown_is_the_games() {
    let strings: GameStrings = STRINGS.parse().unwrap();
    check!()
        .with_type::<CooldownScenario>()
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
            let shown = ability.cooldown.map(|cooldown| {
                cooldown
                    .runs
                    .iter()
                    .map(|run| match run {
                        Run::Text { text, .. } => text.as_str(),
                        Run::QuestIcon => "[quest]",
                    })
                    .collect::<String>()
            });
            assert_eq!(shown, scenario.line());
        });
}
