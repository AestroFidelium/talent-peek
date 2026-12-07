//! The cost line of an ability's tooltip: `Mana: 45`.

use crate::button::{TextError, string};
use crate::catalog::Catalog;
use crate::data::GameData;
use crate::formula::DataRef;
use crate::number::Precision;
use crate::path::FieldPath;
use crate::strings::GameStrings;

/// The vitals an ability may spend, in the order the line looks at them.
const VITALS: [&str; 3] = ["Energy", "Life", "Shields"];

/// The line's markup, for the first vital the button names (`TooltipVitalName`: the key
/// of `Mana: %1`) that the ability spends: `%1` is the button's own text for the cost
/// (`TooltipVitalOverrideText`: the key of a string, or the text itself) or else the cost. `None` when the button names no vital
/// (or an empty one) the ability spends.
pub(crate) fn line(
    data: &GameData,
    strings: &GameStrings,
    abil: Option<&str>,
    button: &str,
) -> Result<Option<String>, TextError> {
    let button_text = |field, vital| {
        data.text(
            Catalog::Button,
            button,
            &FieldPath::of(&[(field, Some(vital))]),
        )
        .map(|key| key.filter(|key| !key.is_empty()))
    };
    for vital in VITALS {
        let Some(name) = button_text("TooltipVitalName", vital)? else {
            continue;
        };
        let shown = if let Some(key) = button_text("TooltipVitalOverrideText", vital)? {
            Some(strings.get(&key).map_or(key, str::to_owned))
        } else {
            spent(data, abil, vital)?
        };
        let Some(shown) = shown else {
            continue;
        };
        return Ok(Some(string(strings, &name)?.replacen("%1", &shown, 1)));
    }
    Ok(None)
}

/// What the ability spends of `vital`, as shown; `None` when nothing.
fn spent(data: &GameData, abil: Option<&str>, vital: &str) -> Result<Option<String>, TextError> {
    let Some(abil) = abil else {
        return Ok(None);
    };
    let path = FieldPath::of(&[("Cost", None), ("Vital", Some(vital))]);
    let cost = data.number(&DataRef::new(Catalog::Abil, abil, path))?;
    Ok(Precision::HUNDREDTHS.format(cost).filter(|_| cost > 0.0))
}
