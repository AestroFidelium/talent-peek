use bolero::check;
use hots_live::game::Game;

use crate::game_support::Session;
use crate::model_support::Model;

#[test]
fn the_game_follows_the_model() {
    check!().with_type::<Session>().for_each(|session| {
        let mut game = Game::default();
        let mut model = Model::default();
        for step in &session.steps {
            let (input, expected) = model.step(step);
            assert_eq!(game.on(input), expected, "{step:?}");
            assert_eq!(game.snapshot(), model.snapshot(), "{step:?}");
        }
    });
}

#[test]
fn a_refused_input_changes_nothing() {
    check!().with_type::<Session>().for_each(|session| {
        let mut game = Game::default();
        let mut model = Model::default();
        for step in &session.steps {
            let (input, _) = model.step(step);
            let before = game.snapshot();
            if game.on(input).is_err() {
                assert_eq!(game.snapshot(), before, "{step:?}");
            }
        }
    });
}
