//! The data layer and the texts, on small catalogs written for the tests.
//!
//! Modules are `#[cfg(test)]` so clippy treats their helpers as test code.

#[cfg(test)]
#[path = "../support/game.rs"]
mod game_support;
#[cfg(test)]
#[path = "../support/golem.rs"]
mod golem_support;
#[cfg(test)]
#[path = "../support/plain.rs"]
mod plain_support;

#[cfg(test)]
mod ability;
#[cfg(test)]
mod appended;
#[cfg(test)]
mod cli;
#[cfg(test)]
mod counting;
#[cfg(test)]
mod data;
#[cfg(test)]
mod export;
#[cfg(test)]
mod export_abilities;
#[cfg(test)]
mod export_counting;
#[cfg(test)]
mod export_vehicles;
#[cfg(test)]
mod game;
#[cfg(test)]
mod growing;
#[cfg(test)]
mod palette;
#[cfg(test)]
mod passive;
#[cfg(test)]
mod quest;
#[cfg(test)]
mod strings;
#[cfg(test)]
mod talent;
#[cfg(test)]
mod talent_row;
#[cfg(test)]
mod tooltip;
#[cfg(test)]
mod tree;
#[cfg(test)]
mod vehicle;
