//! Parsers of external input on arbitrary data: they never panic and reject what is
//! malformed. Long campaigns: `cargo bolero test --test fuzz <name> -T 10min`.

#[cfg(test)]
#[path = "../support/mpq.rs"]
mod mpq_support;

#[cfg(test)]
mod mpq;
#[cfg(test)]
mod versioned;
