//! hots-data: Heroes of the Storm's own data, extracted from its CASC storage, read the
//! way the game reads it, to write the texts of the heroes' talents and abilities.
//!
//! A talent's description is markup with formulas in place of numbers:
//! `Increase Dread's damage by <d ref="Effect,OrpheaDreadLineDamage,…Modifier*100"/>%`.
//! The numbers come from the game's data catalogs, entries that inherit fields from
//! their parents.

pub mod ability;
pub mod appended;
pub mod button;
pub mod catalog;
pub mod constant;
pub mod counting;
pub mod data;
pub mod export;
pub mod face;
pub mod formula;
pub mod game;
pub mod hero;
pub mod hotkey;
pub mod layout;
pub mod listed;
pub mod markup;
pub mod number;
pub mod palette;
pub mod path;
pub mod quest;
pub mod strings;
pub mod talent;
pub mod tooltip;
pub mod upgrade;
pub mod vehicle;

mod cooldown;
mod cost;
mod node;
mod scan;
