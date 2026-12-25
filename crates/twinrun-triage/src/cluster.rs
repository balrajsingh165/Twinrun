//! Groups differences into clusters by signature: record-level kind, or field and pattern.
//! Clusters are kept in an ordered map, so their order never depends on hashing.

use std::collections::BTreeMap;

use twinrun_codec::Decimal;
use twinrun_compare::{Difference, DifferenceKind, Side, Value};
use twinrun_record::{CellError, Decoder, Plan};

use crate::pattern::{Pattern, classify};

/// Default number of examples kept per cluster.
/// Enough to see the pattern without holding many copies of record values.
pub const DEFAULT_EXAMPLES: usize = 5;

/// What every difference in a cluster has in common.
/// Two differences share a cluster exactly when their signatures are equal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Signature {
    /// Legacy records with no target counterpart.
    Missing,
    /// Target records with no legacy counterpart.
    Extra,
    /// Records that repeat the previous key on one side.
    DuplicateKey(Side),
    /// Records whose key could not be decoded on one side.
    InvalidKey(Side),
    /// Differences at one slot that share a pattern.
    Field {
        /// Index of the slot in the plan.
        slot: usize,
        /// How the values differ.
        pattern: Pattern,
    },
}

/// An owned copy of a value, kept as an example after its record is gone.
/// Mirrors `twinrun_compare::Value`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ExampleValue {
    /// An exact number.
    Number(Decimal),
    /// Decoded text.
    Text(String),
    /// Raw bytes of an unparsed slot.
    Bytes(Vec<u8>),
    /// An occurrence beyond its `DEPENDING ON` count.
    Absent,
    /// A slot that could not be decoded.
    Invalid(CellError),
}

impl From<Value<'_>> for ExampleValue {
    /// Copies a borrowed value into an owned one.
    /// Allocates only for text and bytes.
    fn from(value: Value<'_>) -> Self {
        match value {
            Value::Number(number) => Self::Number(number),
            Value::Text(text) => Self::Text(text.to_owned()),
            Value::Bytes(bytes) => Self::Bytes(bytes.to_vec()),
            Value::Absent => Self::Absent,
            Value::Invalid(error) => Self::Invalid(error),
        }
    }
}

/// One example difference of a cluster.
/// Values may hold record data and must be handled under the project's masking policy.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Example {
    /// One-based position of the legacy record, if any.
    pub legacy_record: Option<u64>,
    /// One-based position of the target record, if any.
    pub target_record: Option<u64>,
    /// Key of the record or records.
    pub key: Vec<ExampleValue>,
    /// Legacy value, for field-level differences.
    pub legacy: Option<ExampleValue>,
    /// Target value, for field-level differences.
    pub target: Option<ExampleValue>,
}

/// A group of differences with one signature.
/// `first` records where the cluster was first seen, in comparison order.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Cluster {
    /// What the differences have in common.
    pub signature: Signature,
    /// Number of differences in the cluster.
    pub count: u64,
    /// Sequence number of the first difference, counting every difference from zero.
    pub first: u64,
    /// Up to the configured number of examples, in the order they were seen.
    pub examples: Vec<Example>,
}

/// Accumulates differences into clusters as a comparison runs.
/// Feed it from the comparison's sink, then call `finish`.
#[derive(Debug, Clone)]
pub struct Clusterer {
    /// Clusters by signature.
    clusters: BTreeMap<Signature, Cluster>,
    /// Declared decimal places of each numeric slot.
    scales: Vec<Option<u8>>,
    /// Examples to keep per cluster.
    max_examples: usize,
    /// Number of differences seen so far.
    seen: u64,
}

impl Clusterer {
    /// Creates an empty clusterer for differences from comparisons over `plan`.
    /// Keeps `DEFAULT_EXAMPLES` examples per cluster.
    #[must_use]
    pub fn new(plan: &Plan) -> Self {
        let scales = plan
            .slots()
            .iter()
            .map(|slot| match slot.decoder {
                Decoder::Zoned { scale, .. }
                | Decoder::Packed { scale }
                | Decoder::Binary { scale, .. } => Some(scale),
                Decoder::Text | Decoder::Unparsed => None,
            })
            .collect();
        Self {
            clusters: BTreeMap::new(),
            scales,
            max_examples: DEFAULT_EXAMPLES,
            seen: 0,
        }
    }

    /// Sets how many examples each cluster keeps.
    /// Zero keeps counts only, with no record values at all.
    #[must_use]
    pub const fn with_examples(mut self, count: usize) -> Self {
        self.max_examples = count;
        self
    }

    /// Adds one difference to its cluster, creating the cluster on first sight.
    /// Copies values only while the cluster still needs examples.
    pub fn add(&mut self, difference: &Difference<'_>) {
        let signature = self.signature(difference);
        let sequence = self.seen;
        self.seen = self.seen.saturating_add(1);
        let cluster = self.clusters.entry(signature).or_insert_with(|| Cluster {
            signature,
            count: 0,
            first: sequence,
            examples: Vec::new(),
        });
        cluster.count = cluster.count.saturating_add(1);
        if cluster.examples.len() < self.max_examples {
            cluster.examples.push(Example {
                legacy_record: difference.legacy_record,
                target_record: difference.target_record,
                key: difference.key.values().map(ExampleValue::from).collect(),
                legacy: difference.legacy.map(ExampleValue::from),
                target: difference.target.map(ExampleValue::from),
            });
        }
    }

    /// Returns the number of differences added so far.
    /// Equals the sum of the counts of every cluster.
    #[must_use]
    pub const fn differences(&self) -> u64 {
        self.seen
    }

    /// Returns the clusters, largest first; ties go to the cluster seen first.
    /// The order is fully determined by the differences added.
    #[must_use]
    pub fn finish(self) -> Vec<Cluster> {
        let mut clusters: Vec<Cluster> = self.clusters.into_values().collect();
        clusters.sort_by(|left, right| {
            right
                .count
                .cmp(&left.count)
                .then(left.first.cmp(&right.first))
        });
        clusters
    }

    /// Computes the signature of one difference.
    /// Field differences without values fall back to the kind pattern.
    fn signature(&self, difference: &Difference<'_>) -> Signature {
        match difference.kind {
            DifferenceKind::Missing => Signature::Missing,
            DifferenceKind::Extra => Signature::Extra,
            DifferenceKind::DuplicateKey(side) => Signature::DuplicateKey(side),
            DifferenceKind::InvalidKey(side) => Signature::InvalidKey(side),
            DifferenceKind::Field(mismatch) => {
                let slot = difference.slot.unwrap_or(usize::MAX);
                let scale = self.scales.get(slot).copied().flatten();
                let pattern = match (difference.legacy, difference.target) {
                    (Some(legacy), Some(target)) => classify(mismatch, legacy, target, scale),
                    _ => Pattern::Kind,
                };
                Signature::Field { slot, pattern }
            }
        }
    }
}
