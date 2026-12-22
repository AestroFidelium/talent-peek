//! The upgrades a map gives its vehicles as the match goes on.

use std::collections::HashMap;

use crate::catalog::Catalog;
use crate::data::GameData;
use crate::formula::DataRef;
use crate::path::FieldPath;

/// The fields an upgrade makes larger, by what it adds each time.
#[derive(Debug, Clone, Default)]
pub struct Upgrade(HashMap<DataRef, f64>);

impl Upgrade {
    /// The upgrade with this `CUpgrade` id: the numbers its `EffectArray` adds. One the
    /// data does not have adds nothing.
    pub(crate) fn read(data: &GameData, id: &str) -> Self {
        let definitions = data.definitions(Catalog::Upgrade, id).unwrap_or_default();
        Self(
            definitions
                .iter()
                .flat_map(|definition| definition.children_named("EffectArray"))
                // It also may set a field (a colour): that is not what a number grows by.
                .filter(|effect| matches!(effect.attribute("Operation"), None | Some("Add")))
                .filter_map(|effect| {
                    let field: DataRef = effect.attribute("Reference")?.parse().ok()?;
                    let added = effect.attribute("Value")?.trim().parse().ok()?;
                    Some((without_zeros(&field), added))
                })
                .collect(),
        )
    }

    /// What one upgrade adds to `field`: 0 for one it leaves as it is.
    #[must_use]
    pub fn adds(&self, field: &DataRef) -> f64 {
        self.0
            .get(&without_zeros(field))
            .copied()
            .unwrap_or_default()
    }
}

/// The field, its path [without zeros](FieldPath::without_zeros).
fn without_zeros(field: &DataRef) -> DataRef {
    let path: FieldPath = field.path().without_zeros();
    DataRef::new(field.catalog(), field.entry(), path)
}
