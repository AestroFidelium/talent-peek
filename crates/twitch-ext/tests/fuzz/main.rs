//! Parsers of external input on arbitrary data: they never panic and reject what is
//! malformed. Long campaigns: `cargo bolero test --test fuzz <name> -T 10min`.

#[cfg(test)]
mod ids;
#[cfg(test)]
mod secret;
