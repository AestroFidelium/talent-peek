//! `save.details`: who sits in which slot. The same layout as `replay.details`.

use crate::format::versioned::{Reader, Value};
use crate::player::PlayerId;
use crate::toon::ToonHandle;

use super::SaveError;

/// `"Hero"`, the program id of a Heroes of the Storm account, as a little-endian
/// four-character code.
const HERO_PROGRAM: i64 = 0x6F72_6548;

/// The seated players, in id order, each with their account.
pub(super) fn seats(details: &[u8]) -> Result<Vec<(PlayerId, Option<ToonHandle>)>, SaveError> {
    let details = Reader::new(details)
        .parse()
        .map_err(|_| SaveError::Details)?;
    // { 0: [ { 0: name, 1: toon, …, 9: working-set slot } ] }
    let mut seats = details
        .field(0)
        .and_then(Value::as_array)
        .ok_or(SaveError::Details)?
        .iter()
        .map(|player| {
            let slot = player.field(9).and_then(Value::as_int);
            let id = slot.and_then(|slot| PlayerId::try_from(slot.checked_add(1)?).ok());
            Ok((
                id.ok_or(SaveError::Details)?,
                player.field(1).and_then(toon),
            ))
        })
        .collect::<Result<Vec<_>, SaveError>>()?;
    let listed = seats.len();
    seats.sort_unstable_by_key(|&(id, _)| id);
    seats.dedup_by_key(|&mut (id, _)| id);
    if seats.is_empty() || seats.len() != listed {
        return Err(SaveError::Details);
    }
    Ok(seats)
}

/// `{ 0: region, 1: program, 2: realm, 4: id }`; `None` for a computer player, whose
/// program is not Heroes.
fn toon(toon: &Value) -> Option<ToonHandle> {
    if toon.field(1)?.as_int()? != HERO_PROGRAM {
        return None;
    }
    let part = |field| u32::try_from(toon.field(field)?.as_int()?).ok();
    Some(ToonHandle::new(part(0)?, part(2)?, part(4)?))
}
