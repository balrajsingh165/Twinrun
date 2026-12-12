# 0004. Source policy and a single quality gate

- Status: Accepted
- Date: 2026-12-13
- Requirements: SEC-008, PRD section 18
- Todo: T-002, T-003, T-004

## Context

The founder set these rules for the codebase: standards adapted from NASA/JPL practice for safety-critical code; no comments in code; a docstring of two to three lines on each item; fast code with deliberate use of data structures and algorithms.

Rules that depend on reviewers remembering them decay. A verifier's own quality process has to be reproducible, in the same way its results must be.

## Decision

### Source policy

1. **No comments** in Rust or Python source. Explanation goes in the docstring, the pull request or an ADR.
2. **Docstrings are two to three lines** on every module, type, trait, function, method, constant and test. Struct fields and enum variants may use one line, because a two-line minimum there produced padding and no information.
3. **Test docstrings name the requirement they guard**, which gives traceability from requirement to test without a separate mapping file.
4. `clippy::missing_errors_doc` and `missing_panics_doc` are allowed off, since their required headings do not fit in three lines. Errors are described in prose, and there are no panics to document.
5. **Lint exceptions use `#[expect(lint, reason)]`** on the smallest item. `#[allow]` is denied, so an exception cannot outlive its cause.

### Enforcement

6. `tools/policy_check.py` enforces rules 1 and 2. It lexes Rust with a small scanner that understands string, raw-string and character literals and lifetimes, and uses the standard `tokenize` and `ast` modules for Python. It has its own tests.
7. The compiler and Clippy enforce documentation presence on non-function items, and the safety rules, through the workspace lint tables.

### One gate

8. `tools/verify.py` is the only definition of "passing". It runs formatting, linting, tests, documentation build, dependency policy, the source policy and the tool tests, in that order, and stops at the first failure.
9. CI runs that script and nothing else, on Linux and Windows. There is no separate list of CI checks to drift from local checks.
10. Tool versions used by the gate are pinned.

## Alternatives considered

| Alternative | Why not |
| --- | --- |
| Allow comments, rely on review to keep them accurate | The founder's rule, and stale comments in a verifier are false statements about how verdicts are reached |
| Enforce docstring size by review only | Unenforced style rules decay |
| A Clippy lint or a `dylint` plug-in for the policy | Needs a nightly toolchain or a custom driver, which conflicts with a pinned stable compiler |
| A parser crate for the checker | A dependency for a small job. The checker only needs to tell literals and comments apart |
| A shell script or `Makefile` as the gate | Not portable between Windows workstations and Linux CI without extra tools |
| Separate CI jobs per check | Faster feedback, but two definitions of passing. Can be revisited when the gate becomes slow, by having jobs call single steps of the same script |
| Git pre-commit hooks | Useful as a convenience later, but hooks can be skipped and are not a control |

## Consequences

- A change either passes one command or it does not. New contributors and AI assistants have one thing to run.
- Code must explain itself through names and structure. Occasionally a function is split only to make that possible; that is intended.
- Docstrings are uniformly short. Long explanations move to documents, where they are easier to keep current.
- The checker's lexer is custom code that could misread an unusual construct. Recorded as risk E8.
- The gate is serial and will slow as the workspace grows.

## Verification

- `python tools/verify.py` prints `gate passed` on a clean clone.
- `tools/test_policy_check.py` covers comments in and out of literals, docstring presence and size, and the Python rules.
- Revisit rule 2's sizes if they prove to force uninformative text, and the serial gate when it exceeds about ten minutes.
