//! What a button gives a tooltip: its name and description, through the strings its
//! fields name, and its icon.

use crate::catalog::Catalog;
use crate::data::{GameData, LookupError};
use crate::markup::{Markup, MarkupError};
use crate::path::FieldPath;
use crate::strings::GameStrings;

/// Why a talent's or an ability's text cannot be read.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum TextError {
    /// An entry, its button or one of their fields is missing.
    #[error(transparent)]
    Lookup(#[from] LookupError),
    /// A field the text needs is set nowhere.
    #[error("{catalog} entry {id:?} has no {field}")]
    Unset {
        /// The catalog.
        catalog: Catalog,
        /// The entry.
        id: String,
        /// The field.
        field: &'static str,
    },
    /// The string table has no string for a key the data names.
    #[error("no string {0:?}")]
    MissingString(String),
    /// A string's markup cannot be read.
    #[error(transparent)]
    Markup(#[from] MarkupError),
}

/// A button's name and its tooltip, still to be drawn.
pub(crate) struct ButtonText {
    pub(crate) name: String,
    pub(crate) tooltip: Markup,
}

impl ButtonText {
    /// The strings the button's `Name` and `Tooltip` fields name.
    pub(crate) fn read(
        data: &GameData,
        strings: &GameStrings,
        button: &str,
    ) -> Result<Self, TextError> {
        let string = |field_name| {
            field(data, Catalog::Button, button, field_name)
                .and_then(|key| string(strings, &key).map(str::to_owned))
        };
        let name = string("Name")?;
        let tooltip = string("Tooltip")?.parse()?;
        Ok(Self { name, tooltip })
    }
}

/// A one-segment text field that must be set.
pub(crate) fn field(
    data: &GameData,
    catalog: Catalog,
    id: &str,
    name: &'static str,
) -> Result<String, TextError> {
    data.text(catalog, id, &FieldPath::named(name))?
        .ok_or_else(|| TextError::Unset {
            catalog,
            id: id.to_owned(),
            field: name,
        })
}

/// The string for a key the data names.
pub(crate) fn string<'s>(strings: &'s GameStrings, key: &str) -> Result<&'s str, TextError> {
    strings
        .get(key)
        .ok_or_else(|| TextError::MissingString(key.to_owned()))
}

/// The name of the button's icon texture, in lower case as the extraction writes its
/// files: `Assets\Textures\Storm_UI_Icon_Seer_Bolt.dds` is `storm_ui_icon_seer_bolt`.
pub(crate) fn icon(data: &GameData, button: &str) -> Result<Option<String>, LookupError> {
    Ok(data
        .text(Catalog::Button, button, &FieldPath::named("Icon"))?
        .and_then(|path| {
            let file = path.rsplit(['\\', '/']).next()?;
            let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
            (!stem.is_empty()).then(|| stem.to_ascii_lowercase())
        }))
}
