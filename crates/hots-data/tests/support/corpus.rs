//! The local corpus (`./corpus`, git-ignored). The game's data is `corpus/game`, a link to
//! the game extracted from CASC; tests that read it are `#[ignore]`d, and
//! `tools/gate all` runs them when the corpus is there.

use std::path::{Path, PathBuf};

use hots_data::catalog::Catalog;
use hots_data::game::Game;
use hots_data::tooltip::Run;

/// The extracted game: `$TALENT_PEEK_CORPUS/game`, else `corpus/game` at the repository
/// root.
pub(crate) fn game() -> PathBuf {
    std::env::var_os("TALENT_PEEK_CORPUS")
        .map_or_else(
            || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus"),
            PathBuf::from,
        )
        .join("game")
}

/// The extracted game, loaded.
pub(crate) fn load() -> Game {
    let root = game();
    Game::load(&root).unwrap_or_else(|error| panic!("{}: {error:#}", root.display()))
}

/// The heroes that have a talent tree.
pub(crate) fn heroes(game: &Game) -> Vec<&str> {
    let mut heroes: Vec<_> = game
        .data
        .ids(Catalog::Hero)
        .filter(|id| {
            game.hero(id)
                .is_ok_and(|hero| hero.talents().next().is_some())
        })
        .collect();
    heroes.sort_unstable();
    heroes
}

/// The runs' text as a hero of `level` reads it.
pub(crate) fn plain_at(level: u8, runs: &[Run]) -> String {
    runs.iter()
        .map(|run| match run {
            Run::Text { text, .. } => text.clone(),
            Run::Growing { number, .. } => number.precision.format(number.at(level)).unwrap(),
            // Heroes' numbers grow with their levels only.
            Run::Upgraded { number, .. } => number.precision.format(number.value).unwrap(),
            Run::QuestIcon => "[quest]".to_owned(),
        })
        .collect()
}
