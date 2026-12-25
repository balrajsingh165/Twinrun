//! Groups comparison differences into clusters by field and difference pattern.
//! Turns thousands of differing records into a few explainable causes, deterministically.

mod cluster;
mod pattern;

pub use cluster::{Cluster, Clusterer, DEFAULT_EXAMPLES, Example, ExampleValue, Signature};
pub use pattern::{Direction, NumericPattern, Pattern, TextPattern};
