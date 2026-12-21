//! The accounts on this machine: `Accounts/<id>/<handle>/`, one folder per account
//! that ever played here.

use std::collections::BTreeSet;
use std::path::Path;

use crate::toon::ToonHandle;

use super::entries;

/// Every account with a folder under `accounts`. Best-effort, like the save scan: a
/// folder that cannot be listed holds none, and a name that is no handle is skipped.
pub(super) fn on_this_machine(accounts: &Path) -> BTreeSet<ToonHandle> {
    entries(accounts)
        .flat_map(|account| entries(&account))
        .filter(|handle| handle.is_dir())
        .filter_map(|handle| handle.file_name()?.to_str()?.parse().ok())
        .collect()
}
