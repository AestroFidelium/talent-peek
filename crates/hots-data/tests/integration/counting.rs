//! How a quest counts: the count that completes it, and which of the counters that come
//! with a talent or a hero is the quest's.

use std::fmt::Write as _;

use hots_data::counting::{Counting, Goal, GoalKind, Place, Source};
use hots_data::data::GameData;
use hots_data::hero::Hero;
use hots_data::quest::Quest;
use hots_data::strings::GameStrings;
use hots_data::talent::TalentText;

use crate::game_support::palette;

const SHARED: &str = r###"
  <CHero default="1"><Unit value="Hero##id##"/></CHero>
  <CBehaviorTokenCounter default="1" id="StormQuestToken">
    <Face value="##id##"/>
    <BehaviorCategories index="Quest" value="1"/>
    <AtMaxEvents EventId="QuestComplete"/>
  </CBehaviorTokenCounter>
  <CButton default="1">
    <Name value="Button/Name/##id##"/>
    <Tooltip value="Button/Tooltip/##id##"/>
  </CButton>
  <CTalent default="1"><Face value="AxeTalent"/></CTalent>
  <CButton id="AxeTalent"/>
  <CButton id="AxeQuest"/>"###;

/// A game with the hero Axe, whose texts end with `text`.
struct Game {
    data: GameData,
    strings: GameStrings,
}

impl Game {
    fn new(files: &[&str], text: &str) -> Self {
        let mut data = GameData::default();
        for file in [SHARED].iter().chain(files) {
            data.add_catalog(&format!("<Catalog>{file}</Catalog>"))
                .unwrap();
        }
        let strings = format!(
            "Button/Name/AxeTalent=Axes\nButton/Tooltip/AxeTalent={text}\n\
             Button/Name/AxeQuest=Axes\nButton/Tooltip/AxeQuest={text}\n"
        );
        Self {
            data,
            strings: strings.parse().unwrap(),
        }
    }

    fn hero(&self) -> Hero {
        Hero::read(&self.data, "Axe").unwrap()
    }

    fn talent(&self) -> Option<Counting> {
        let hero = self.hero();
        TalentText::read(&self.data, &self.strings, &palette(), &hero, "AxeTalent")
            .unwrap()
            .counting
    }

    fn quest(&self) -> Option<Counting> {
        let hero = self.hero();
        let quests = hero.quests(&self.data).unwrap();
        Quest::read(&self.data, &self.strings, &palette(), &hero, &quests[0])
            .unwrap()
            .counting
    }
}

/// The goal of a talent whose counter has these fields, and whose text says `text`.
fn goal(fields: &str, text: &str) -> Option<Goal> {
    let entries = format!(
        r#"<CHero id="Axe"/>
           <CTalent id="AxeTalent">
             <RankArray><BehaviorArray value="AxeToken"/></RankArray>
             <QuestData StackBehavior="AxeToken" TargetCount="400"/>
           </CTalent>
           <const id="$AxeGoal" value="60"/>
           <CBehaviorTokenCounter id="AxeToken" parent="StormQuestToken">{fields}</CBehaviorTokenCounter>"#
    );
    Game::new(&[&entries], text).talent().unwrap().goal
}

#[test]
fn a_quest_is_complete_at_its_counters_most_or_where_its_events_say() {
    let of = |kind| move |count| Some(Goal { count, kind });
    let [reached, passed, gambit] = [GoalKind::Final, GoalKind::Passed, GoalKind::Gambit].map(of);
    let milestone = r#"<ConditionalEvents Compare="GE" CompareValue="10"><Event EventId="QuestMilestone"/></ConditionalEvents>"#;
    for (fields, expected) in [
        (r#"<Max value="15"/>"#, reached(15.0)),
        (r#"<Max value="$AxeGoal"/>"#, reached(60.0)),
        // A milestone is not the end.
        (&format!(r#"<Max value="30"/>{milestone}"#), reached(30.0)),
        // The engine's own most, where the data sets none (Hanzo's Target Practice).
        ("", reached(5.0)),
        // Chen's Accumulating Flame: complete at 80 and counting on.
        (
            r#"<Max value="9999"/><ConditionalEvents Compare="GE" CompareValue="80"><Event EventId="QuestComplete"/></ConditionalEvents>"#,
            passed(80.0),
        ),
        // Auriel's Increasing Clarity: complete at 25, the count then set to its most.
        (
            r#"<Max value="90"/><ConditionalEvents CompareValue="25"><Event Effect="AxeSet"/></ConditionalEvents>"#,
            reached(25.0),
        ),
        // Mephisto's Unyielding Power: a reward on the way.
        (
            r#"<Max value="40"/><ConditionalEvents Compare="GE" CompareValue="20"><Event Effect="AxeSharpen"/></ConditionalEvents>"#,
            reached(40.0),
        ),
        // Johanna's Divine Fortress: five at first, and one less with every death.
        (r#"<Max value="5"/><Init value="5"/>"#, gambit(5.0)),
        (r#"<Max value="5"/><Init value="1"/>"#, reached(5.0)),
        // No end but the counter's own, far away.
        (r#"<Max value="1000"/>"#, None),
        (r#"<Max value="65535"/>"#, None),
        (&format!(r#"<Max value="9001"/>{milestone}"#), None),
    ] {
        assert_eq!(goal(fields, "Throw axes."), expected, "{fields}");
    }
}

#[test]
fn a_far_goal_counts_when_the_text_names_it() {
    let fields = r#"<Max value="30000"/>"#;
    let named = Some(Goal {
        count: 30_000.0,
        kind: GoalKind::Final,
    });
    assert_eq!(
        goal(fields, "Upon 12000 damage, or 30000 of it, more."),
        named
    );
    assert_eq!(
        goal(fields, "Upon <d ref=\"Behavior,AxeToken,Max\"/> damage."),
        named
    );
    assert_eq!(goal(fields, "Upon 130000 damage, or 300001."), None);
}

/// Where the counter of `quest` is among the `added` ones of a talent, defined as
/// `files` have them.
fn place(files: &[&str], added: &[&str], quest: &str) -> Place {
    let mut behaviors = String::new();
    for id in added {
        write!(behaviors, r#"<BehaviorArray value="{id}"/>"#).unwrap();
    }
    let talent = format!(
        r#"<CHero id="Axe"/>
           <CTalent id="AxeTalent"><RankArray>{behaviors}</RankArray><QuestData StackBehavior="{quest}"/></CTalent>"#
    );
    let files: Vec<&str> = files.iter().copied().chain([talent.as_str()]).collect();
    Game::new(&files, "Throw axes.").talent().unwrap().place
}

const TOKENS: &str = r#"
  <CBehaviorTokenCounter id="Hits"/>
  <CBehaviorBuff id="Sharp"/>
  <CBehaviorBuff id="Heavy"/>
  <CBehaviorTokenCounter id="Kills"/>
  <CBehaviorTokenCounter id="Master"/>"#;

#[test]
fn a_counters_place_is_by_the_order_the_data_lists_behaviors_in() {
    let talent = |offset, rank, of| Place {
        source: Source::Talent,
        offset,
        rank,
        of,
    };
    let all = ["Master", "Hits", "Sharp", "Kills", "Hits", "Unknown"];
    assert_eq!(place(&[TOKENS], &["Hits"], "Hits"), talent(0, 0, 1));
    // The talent lists them in an order of its own, one twice, and other behaviors.
    assert_eq!(place(&[TOKENS], &all, "Hits"), talent(0, 0, 3));
    assert_eq!(place(&[TOKENS], &all, "Kills"), talent(3, 1, 3));
    assert_eq!(place(&[TOKENS], &all, "Master"), talent(4, 2, 3));
}

#[test]
fn a_behavior_an_earlier_file_refers_to_comes_with_that_file() {
    // Xal'atath's: an effect of the shared data changes a field of her quest's counter.
    let effect = r#"
      <CBehaviorTokenCounter id="Shared"/>
      <CEffectModifyCatalogNumeric id="Late">
        <EffectArray Operation="Set" Reference="Behavior,Master,Min" Value="0"/>
        <EffectArray Operation="Set" Reference="Effect,Kills,Amount" Value="0"/>
      </CEffectModifyCatalogNumeric>"#;
    let place = place(&[effect, TOKENS], &["Hits", "Master", "Kills"], "Master");
    assert_eq!((place.offset, place.rank, place.of), (0, 0, 3));
}

#[test]
fn a_talent_may_go_by_the_count_of_a_quest_of_the_hero() {
    // Nazeebo's Vile Infection: at 175 of what Voodoo Ritual counts anyway.
    let game = Game::new(
        &[r#"<CHero id="Axe"/>
             <CUnit id="HeroAxe"><BehaviorArray Link="AxeBase"/><BehaviorArray Link="AxeQuest"/></CUnit>
             <CBehaviorTokenCounter id="AxeBase"/>
             <CBehaviorTokenCounter id="AxeQuest" parent="StormQuestToken"><Max value="65000"/></CBehaviorTokenCounter>
             <const id="$AxeGoal" value="175"/>
             <CTalent id="AxeTalent"><QuestData StackBehavior="AxeQuest" TargetCount="$AxeGoal"/></CTalent>"#],
        "Throw axes.",
    );
    let place = Place {
        source: Source::Hero,
        offset: 1,
        rank: 1,
        of: 2,
    };
    assert_eq!(
        game.talent(),
        Some(Counting {
            goal: Some(Goal {
                count: 175.0,
                kind: GoalKind::Passed
            }),
            place,
        })
    );
    // The hero's quest itself has no end.
    assert_eq!(game.quest(), Some(Counting { goal: None, place }));
}

#[test]
fn a_talent_that_is_no_quest_or_whose_counter_nothing_adds_has_no_count() {
    for talent in [
        r#"<CTalent id="AxeTalent"/>"#,
        r#"<CTalent id="AxeTalent"><QuestData StackBehavior=""/></CTalent>"#,
        r#"<CTalent id="AxeTalent"><QuestData StackBehavior="Hits"/></CTalent>"#,
        r#"<CTalent id="AxeTalent"><QuestData StackBehavior="Gone"/></CTalent>"#,
    ] {
        let game = Game::new(&[r#"<CHero id="Axe"/>"#, TOKENS, talent], "Throw axes.");
        assert_eq!(game.talent(), None, "{talent}");
    }
}

#[test]
fn a_quest_counted_by_no_token_counter_has_no_count() {
    let game = Game::new(
        &[r#"<CHero id="Axe"/>
             <CUnit id="HeroAxe"><BehaviorArray Link="Buff"/></CUnit>
             <CBehaviorBuff id="Buff"><Face value="AxeQuest"/><BehaviorCategories index="Quest" value="1"/></CBehaviorBuff>"#],
        "Throw axes.",
    );
    assert_eq!(game.quest(), None);
}
