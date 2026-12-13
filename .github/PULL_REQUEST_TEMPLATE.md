## What and why

<!-- One paragraph: the change and the reason for it. Link the todo item (T-xxx) and requirement IDs (for example CMP-003). -->

## How it was verified

<!-- Paste the tail of `python tools/verify.py`. Name the tests that fail without this change. -->

## Checklist

- [ ] `python tools/verify.py` passes locally
- [ ] Every new function, type and module has a two-to-three line docstring and the code has no comments
- [ ] New behaviour has a test whose docstring names the requirement it guards
- [ ] No new `unsafe`, `unwrap`, `expect`, `panic!`, recursion or unbounded loop
- [ ] Every lint exception uses `#[expect(..., reason = "...")]`
- [ ] New dependencies are justified in the description and pass `cargo deny check`
- [ ] No production data, secrets or customer identifiers in code, tests, fixtures or logs
- [ ] `todo.md` is updated: finished items ticked with the completion date
- [ ] Docs in `docs/` are updated when behaviour, formats, interfaces or security posture changed
- [ ] Anything that affects a verdict is deterministic and covered by a determinism test
