# EH3D-DESIGN-HISTORY: status

## Current state

EH3D-DESIGN-HISTORY is early code on a computer: a Rust library and a command line (`check`, `log`, `compare`, `diff`, `record`, `between`, in eight languages) that read a history of operations chained by SHA-256, check it, print it and compare two histories. A seeded twin of the design tool makes the operations, injects five faults and recovers to the last clean operation. It also derives operations from two saved revisions of a `.eh3d` project or a PHOENIX-CAD project; the entries of a PHOENIX-PCB board and schematic are compared by their identifiers (tried on a test board, not on one saved by PHOENIX-PCB); the tests use two project files that PHOENIX-CAD 0.2.2 wrote from its own example. No requirement is validated.

## Capabilities

The official state of each capability is in `REQUIREMENTS.md`. The register has 29 requirements: 22 implemented, 6 prototype, 1 planned and 0 validated. By progress: 22 done, 6 partial, 0 pending and 1 blocked. This page never states a state that `REQUIREMENTS.md` does not.

## Open questions

* How fine-grained the semantic events of the first version should be.
* Whether the design tool will write its edits one by one, or only saved revisions are compared.

## What it needs from other repositories

* EH3D-PHOENIX-CAD: the format of its project file, read here (not a build dependency).
* EH3D-PHOENIX-PCB and the other programs: stable identities of their objects, to be compared by meaning.
* EH3D-COMMON: the project container, the command kit and the languages (built from the sibling folder).

## Known technical debt and omitted tests

* 110 tests of the Rust code (nine of them keep this register true) and the 68 of the base (65 of them test the shared tools of the base); the Rust tests build their own histories, and the revision tests read project files written by PHOENIX-CAD (format versions 1, 2, 7 and 8 of its mechanical design); `tests/flow.rs` checks the step of this program in the example flow (`SUITE_FLOW.md`).
* Nine of the tests run the simulation: the five faults that can be injected (a changed operation, a missing one, a state that points nowhere, a use after deletion, an operation without a kind), the recovery to the last clean operation and the search by halving over a long history. What is pending is a design tool that writes its operations.
* `cargo deny` is not run yet.
