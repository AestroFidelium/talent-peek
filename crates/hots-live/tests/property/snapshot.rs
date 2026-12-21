use bolero::check;
use hots_live::game::Game;
use hots_live::snapshot::{Phase, PlayerView, Snapshot};
use serde_json::{Map, Value, json};

use crate::game_support::Session;
use crate::model_support::Model;

/// The JSON a snapshot should be, key by key, as the module documents it.
fn documented(snapshot: &Snapshot) -> Value {
    let phase = match snapshot.phase {
        Phase::Idle => "idle",
        Phase::Loading => "loading",
        Phase::Playing => "playing",
        Phase::Ended => "ended",
    };
    let players: Vec<Value> = snapshot.players.iter().map(player).collect();
    let mut keys = json!({ "s": phase, "p": players });
    if let Some(streamer) = snapshot.streamer {
        keys["m"] = Value::from(streamer);
    }
    keys
}

fn player(view: &PlayerView) -> Value {
    let mut keys = Map::new();
    let mut put = |key: &str, value: Option<Value>| {
        if let Some(value) = value {
            keys.insert(key.into(), value);
        }
    };
    put("n", view.name.as_deref().map(Value::from));
    put("c", view.clan.as_deref().map(Value::from));
    put("t", view.team.map(|team| Value::from(i64::from(team))));
    put("a", view.toon.map(|toon| Value::from(toon.to_string())));
    put("h", view.hero.as_deref().map(Value::from));
    put("l", (view.level > 0).then(|| Value::from(view.level)));
    let talents: Vec<&str> = view.talents.iter().map(AsRef::as_ref).collect();
    put("tl", (!talents.is_empty()).then(|| Value::from(talents)));
    put(
        "k",
        (view.takedowns > 0).then(|| Value::from(view.takedowns)),
    );
    put("d", (view.deaths > 0).then(|| Value::from(view.deaths)));
    put(
        "x",
        view.stats.map(|s| {
            json!([
                s.hero_damage,
                s.siege_damage,
                s.healing,
                s.damage_taken,
                s.experience
            ])
        }),
    );
    Value::Object(keys)
}

#[test]
fn a_snapshot_serializes_to_the_documented_json() {
    check!().with_type::<Session>().for_each(|session| {
        let mut game = Game::default();
        let mut model = Model::default();
        for step in &session.steps {
            let (input, _) = model.step(step);
            let _ = game.on(input);
            let snapshot = game.snapshot();
            assert_eq!(
                serde_json::to_value(&snapshot).unwrap(),
                documented(&snapshot)
            );
        }
    });
}
