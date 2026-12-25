# Triage reference: `twinrun-triage`

This document describes code that exists today: grouping the differences a comparison reports into clusters, each with a signature that suggests a cause, a count, where it was first seen, and examples.

A run of 1.2 million records with 3,400 differing ones (PRD journey A) is unreadable as rows. The same run as four clusters is a work list.

## 1. What it does

```rust
use twinrun_triage::Clusterer;

let mut clusterer = Clusterer::new(&plan);
let summary = comparison.run(legacy, target, |difference| clusterer.add(difference))?;
for cluster in clusterer.finish() {
    // cluster.signature, cluster.count, cluster.first, cluster.examples
}
```

Requirements served: TRI-001 (clustering by field and difference pattern), TRI-002 (count, first seen, examples). The clustering is deterministic; no model is involved (PRD section 14).

## 2. Signatures

Two differences share a cluster exactly when their signatures are equal.

| Signature | Groups |
| --- | --- |
| `Missing` | Legacy records with no target counterpart |
| `Extra` | Target records with no legacy counterpart |
| `DuplicateKey(side)` | Records repeating the previous key on one side |
| `InvalidKey(side)` | Records whose key could not be decoded on one side |
| `Field { slot, pattern }` | Differences at one field that share a pattern |

### Numeric patterns

Tried in this order; the first that fits wins.

| Pattern | Rule | Usual cause |
| --- | --- | --- |
| `LastPlace(direction)` | The gap is exactly one unit in the field's last declared decimal place | A different rounding mode, such as half-up against half-even |
| `SignFlipped` | Same magnitude, opposite signs | A lost or inverted sign |
| `Shifted { direction, places }` | Same sign, and one magnitude is the other times 10 to the power 1 to 6 | A misplaced implied decimal point |
| `Other(direction)` | Any other gap | Logic difference; read the examples |

`direction` is `TargetHigher` or `TargetLower`; for `Shifted` it says which side has the larger magnitude. Opposite errors land in separate clusters, because they usually have different causes.

`LastPlace` says the gap is one unit in the last place, which is what a rounding-mode difference produces. Labelling which rounding mode each side used (CMP-009) needs the unrounded value and is not done.

### Text patterns

| Pattern | Rule |
| --- | --- |
| `TrailingSpaces` | Equal after removing trailing spaces |
| `Padding` | Equal after removing leading and trailing spaces |
| `Case` | Equal ignoring letter case |
| `LegacyBlank` | Legacy is blank, target is not |
| `TargetBlank` | Target is blank, legacy is not |
| `Other` | Any other difference |

### Other patterns

| Pattern | Rule |
| --- | --- |
| `Bytes` | Unparsed bytes differ |
| `Presence(direction)` | Only one side has a `DEPENDING ON` occurrence; `TargetHigher` means only the target has it |
| `LegacyInvalid(error)` | The legacy value failed to decode with this error |
| `TargetInvalid(error)` | The target value failed to decode with this error |
| `Kind` | Values of different kinds |

## 3. Clusters

| Field | Meaning |
| --- | --- |
| `signature` | What the differences have in common |
| `count` | How many differences the cluster holds |
| `first` | Sequence number of its first difference, counting every difference of the run from zero |
| `examples` | Up to `DEFAULT_EXAMPLES` (5) examples, in the order seen: record positions, key, and both values |

`finish()` returns clusters largest first; ties go to the cluster seen first. Clusters are held in an ordered map, so nothing depends on hashing, and the same differences always produce the same list.

## 4. Data held in examples

Examples copy record values, so they hold whatever the fixture holds, masked or not. `with_examples(0)` keeps counts only and retains no record values at all, for results that must leave a restricted environment. See [data handling](security/data-handling.md).

Classifying a difference allocates nothing; values are copied only while a cluster still needs examples, so memory is bounded by the number of clusters times the example limit.

## 5. Tests

7 tests. Each names the requirement it guards.

| Test | Proves |
| --- | --- |
| `five_defects_make_five_clusters` | The TRI-001 acceptance criterion: a 1,000-record corpus with five injected defects (rounding, decimal point, case, dropped records, blanked code) yields exactly five clusters, each with its exact count, even where defects land on the same records |
| `clusters_carry_counts_first_sight_and_examples` | TRI-002: ordering by size, example cap, keys, record positions and both values |
| `examples_can_be_disabled` | Counts without retained values |
| `identical_inputs_produce_no_clusters` | Clustering adds nothing the comparison did not report |
| `clustering_is_deterministic` | Same differences, same clusters, same order |
| `pattern::tests::numeric_patterns`, `text_patterns` | Each pattern rule, including negative values and the fallback |

## 6. Not yet supported

| Item | Todo |
| --- | --- |
| Condition mining: the input predicate that separates differing from matching records | T-400 (TRI-003) |
| Rounding-mode labelling | T-401 (CMP-009) |
| Cluster status, classification and regression tracking across runs | T-243, T-244 |
| Clustering by transaction type and input features | Needs fixture tags (T-147) |
