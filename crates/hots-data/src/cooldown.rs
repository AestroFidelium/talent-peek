//! The cooldown line of an ability's tooltip: `Cooldown: 10 seconds`.

use crate::button::{TextError, string};
use crate::catalog::Catalog;
use crate::data::GameData;
use crate::formula::DataRef;
use crate::number::Precision;
use crate::path::FieldPath;
use crate::strings::GameStrings;

/// `Cooldown: `, which starts every cooldown line.
const COLON: &str = "e_gameUIStringCooldownColon";
/// `Charge Cooldown: `, in its place for charges.
const CHARGE_COLON: &str = "e_gameUIStringChargeCooldownColon";
/// `Cooldown: %1 second`.
const ONE_SECOND: &str = "UI/AbilTooltipCooldown";
/// `Cooldown: %1 seconds`.
const SECONDS: &str = "UI/AbilTooltipCooldownPlural";

/// The line's markup: `Cooldown: ` and the button's own text for it
/// (`TooltipCooldownOverrideText`: the key of a string, or the text itself), else the time the ability's charges come back in
/// (`Charge Cooldown: 9 seconds` when it has more than one), else its cooldown. `None`
/// when the button hides it (`TooltipFlags[ShowCooldown]` 0) or there is no time: the
/// cooldown between two uses of a charge is not shown.
pub(crate) fn line(
    data: &GameData,
    strings: &GameStrings,
    abil: Option<&str>,
    button: &str,
) -> Result<Option<String>, TextError> {
    let button_text = |path| data.text(Catalog::Button, button, &path);
    let shown = button_text(FieldPath::of(&[("TooltipFlags", Some("ShowCooldown"))]))?;
    if shown.as_deref() == Some("0") {
        return Ok(None);
    }
    if let Some(key) =
        button_text(FieldPath::named("TooltipCooldownOverrideText"))?.filter(|key| !key.is_empty())
    {
        return Ok(Some(format!(
            "{}{}",
            string(strings, COLON)?,
            strings.get(&key).unwrap_or(&key)
        )));
    }
    let Some(abil) = abil else {
        return Ok(None);
    };
    let cost = |field, name| {
        let path = FieldPath::of(&[("Cost", None), (field, None), (name, None)]);
        data.number(&DataRef::new(Catalog::Abil, abil, path))
    };
    let charge = cost("Charge", "TimeUse")?;
    let (seconds, colon) = if charge > 0.0 {
        let charges = cost("Charge", "CountMax")?;
        (charge, if charges > 1.0 { CHARGE_COLON } else { COLON })
    } else {
        (cost("Cooldown", "TimeUse")?, COLON)
    };
    let Some(time) = Precision::HUNDREDTHS
        .format(seconds)
        .filter(|_| seconds > 0.0)
    else {
        return Ok(None);
    };
    let template = string(strings, if time == "1" { ONE_SECOND } else { SECONDS })?;
    // The templates start with `Cooldown: `; charges put theirs in its place.
    let line = template
        .replacen(string(strings, COLON)?, string(strings, colon)?, 1)
        .replacen("%1", &time, 1);
    Ok(Some(line))
}
