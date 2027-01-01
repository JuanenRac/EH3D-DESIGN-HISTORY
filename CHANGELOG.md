# Changelog

All notable changes to this project are documented here.

## [Unreleased]

## [0.1.1] - Newer enclosure designs and cut histories

**Comparison:** mechanical designs of PHOENIX-CAD are compared object by object in more format versions, and what cannot be compared is told.

**History:** a changed order of steps is a difference, and `check --expect-last` shows a history that was cut or built again.

### Fixed

- Two steps of a design in another order are a difference (`cad/step-order`); they were reported as no difference.
- A record of a branch that differs (program version, dependencies, seal or signature) is warned about by `diff` and `record`.
- `check --expect-last HASH` shows a history whose last operations were cut off or whose chain was built again, and the documents say what a clean chain does not prove.
- A state name made only of digits is refused: it hid the operation of that number.
- The most bytes of the audit log of a project that are read is the setting `max_audit_bytes`.
- A change of documents only runs the tests, because they read those documents.

- **Newer enclosure designs are compared object by object:** `diff` and `record` read the mechanical design of PHOENIX-CAD in its format versions 1 to 8, so a design with extrusions, patterns, parts, turned bodies, number variables or outlines lists the steps that changed instead of one block, and adding the first extrusion no longer tells every step as removed.
- **What cannot be compared by objects is told:** a mechanical design of a newer format, or with text that is not understood, is compared as one block on both sides, `diff` and `record` warn with the code `PHOENIX-DHIS-006` on the error output (eight languages) and the recorded operation says so.
- A zizmor check of the GitHub workflows runs on every pull request and push that changes them; it is advice, only findings of high severity or above fail the run.

## [0.1.0] - The flow between the five traceability programs

### Added

- **A board is compared by meaning:** the components, nets, tracks, vias and the other entries of `pcb/board.json` and `pcb/schematic.json` are objects of a revision by their identifiers, so `diff` and `record` say which part changed instead of saying that a file did.
- **An example of the flow between the programs of the suite** (`docs/SUITE_FLOW.md`), with a test that writes the history the next program reads.

### Changed

- **The documents follow the flow between the programs:** the eight README files, the documents in `docs/` and the repository tree state what the repository does now, with the current numbers of tests and requirements.
- **One word for one thing in the translations:** Spanish says "archivo" (it said "fichero" in places); Chinese says "机器" for the machine. The term the suite already used most was taken; no native speaker reviewed it.
- **One word for one thing, as the glossary of translations of the suite says:** the Portuguese texts about deleted objects say apagar.

### Fixed

- **`--help` and `-h` print the usage and end with 0 (fix).** They printed it on the error output as a wrong use (exit code 2), although the convention of the suite says that `--help` ends with 0.

### Added

- **The operations of a real project:** `diff` shows what differs between two revisions of a `.eh3d` project or of a PHOENIX-CAD project file, `record` adds those operations (and the saves and signatures the programs wrote in the project log) to a history and can name the state, and `between` compares two named states by their net effect. Parameters, variables, steps (kept by their identity when renamed), board holes and domains of PHOENIX-CAD are compared by meaning; the files of other programs by their SHA-256. An existing file is never replaced and a history with findings is not extended. 11 new tests, two of the project files written by PHOENIX-CAD 0.2.2.

- **Eight languages:** the command line, its findings and errors speak English, Spanish, German, French, Italian, Japanese, Chinese and European Portuguese (`--lang`, or the language of the system). Codes, identities and the history itself do not change with the language.

- The library and program now also build against the project container and the languages of EH3D-COMMON; the third-party notices list the crates that brings.

## [0.0.9] - Shared command kit, one lint block and refreshed documents

### Changed

- Documentation: the At a glance table and the tests badge count the Rust tests together with the base tests, the stack names Rust, and the quick start, testing and build sections describe the Rust code (including that EH3D-COMMON must be cloned beside the repository)

- The requirement row of the project status in the eight READMEs gives the numbers of the register of requirements (implemented, prototype and planned).

- The README now starts with the name and e-mail of the author.

- The third-party notices list every dependency of this version again.

- **The lints are the same block in every Rust repository of the suite:** `[workspace.lints.rust]` refuses unsafe code and `[workspace.lints.clippy]` denies the default groups plus `dbg_macro`, `todo` and `unimplemented`; every package takes the block with `[lints] workspace = true`.

- **The checked output, the text of a file printed on one line and the bounded read of an input file come from the shared command kit:** `eh3d-cli-kit` of EH3D-COMMON holds what the command line carried as its own copy; the exit codes are the convention of the whole suite and do not change: 0 done, 1 a check that did not pass, 2 a wrong use or an input that cannot be used.

- **No workflow runs on a timer any more:** the scheduled triggers (and the notice sent to the central dashboard, where there was one) are removed, so GitHub Actions only works on the software of this repository when it changes or when a person starts it.

## [0.0.8] - Files are read with their size limit held, and a result that cannot be written is told, and many more tests of the chain of a history

- **15 more tests** of the Rust code (`tests/chain.rs`), with a fixed seed: a history built by appending is always clean; a change of any one of the eight fields of any operation, the removal of an operation, the swap of two and the repetition of one are found; a reference to a deleted object is told once for each use and creating the object again clears it; the comparison of two histories that share a start mirrors when they are swapped; the halving finds the first bad operation wherever it is and asks few questions (at most 12 for 1000 operations); a history written and read again is the same, a file cut at any place is an error and never a panic, and hostile files (a state written twice, very deep nesting, a field that is not known) are refused; the limits of the settings hold on both sides. No program code changed. Written on a branch and run on one computer only (`cargo clippy -D warnings` and `cargo test`).

- **Every code file carries the header of authorship with the mail of the author:** the name of the repository and the path of the file, the author with his mail and the licence; `tools/headers.py` writes it (`--write`) and `tools/ci_validate.py` fails on a code file without it.
- **The validation of the repository refuses the address of a real machine of the workshop:** `tools/ci_validate.py` (the shared copy) fails when a tracked file holds it and asks for an address of the documentation range (192.0.2.0/24).
- **A result that cannot be written ends with the exit code 2:** an error writing the result (a full disk, a closed pipe) was ignored and the program ended with 0 and a JSON cut short; every write and the flush at the end are now checked.
- **An input file is read with its size limit held while it is read:** only a regular file is read (a device or a named pipe is refused) and a file that grows past `max_file_bytes` after its size was looked at is refused instead of being read whole.
- **4 more tests** of the Rust code, for the above.

## [0.0.7] - Settings files with a byte order mark are read

- **The test count in the README is the current one:** the README in the eight languages says 74 tests of the Rust code, as the status page does; the translations have no native review.
- **A settings file saved with a byte order mark is read:** editors of Windows put the mark at the start of a UTF-8 file and the first line was refused as an unknown key. A history saved that way was already read.
- **12 more tests** of the Rust code: the settings with a byte order mark and the numbers and kinds they refuse, the search by halving with a condition that goes bad and good again, a kind written with another case or a space, an object deleted, created and deleted again, the order of the findings, recovering a recovered history, the generator from every corner of the seed, a twin that goes on from a history with nothing alive, and a directory, a file that is not text and an empty history in the command line.

## [0.0.6] - A name read from a file can no longer forge a line of the output

- **A name read from a file can no longer forge a line of the output:** line breaks and control characters in the error messages (and Unicode line separators anywhere in the output) are printed as spaces. What is compared, hashed and the exit codes do not change.
- **1 more test** of the Rust code, for the above.

## [0.0.5] - Correct recovery of damaged histories, and many more tests

- **The recovery of a damaged history cuts at the right place:** it looked for the number the faulty operation carried, so an operation numbered 0 stayed in the result and one that copied the number of an earlier one cut away good operations. It now uses the place in the list, and drops a state with an empty name.
- **A named state written twice is refused** instead of the last one replacing the first in silence.
- **A line feed in the file can no longer write lines of its own** in the output of `check`, `log` and `compare`.
- **10 more tests** of the Rust code: every field is covered by its hash, a history cut at every place, a seeded campaign of damage and the number of questions of the search by halving.
- **More tests, for the shared tools of the base and for the history:** `tools/test_shared_tools.py` adds 65 tests that run the lessons linter, the workflow check, the CHANGELOG check of a pull request and the banner check on small inputs made by the test itself (findings, baselines, exit codes and the shape of what they print). The Rust code gets 14 more: a changed summary is one finding that names the place of the operation, two operations that swap places break the chain, an empty history is clean and has no bad operation, the comparison read from the other side swaps what only each one did, the halving finds the turning point for each of 40 places, a history of 5000 operations is chained and clean, a text that is not an object is an error and never a panic, naming a state again replaces it, a refused operation leaves the history as it was, text in any script is written and read back with the same hashes, and the codes keep their order.
- **The register of requirements names a test for each row:** `docs/REQUIREMENTS.md` has one row for each capability with an identifier (`DHIS-001` on), its state (planned, prototype, implemented or validated), how far it is (done, partial, pending or blocked), its evidence (simulator, host-test or none), the test that shows it and its limits; a capability that is not written names the test that will show it. `tests/reqs.rs` reads the table and fails when a test does not exist, when a state does not agree with the progress or the evidence, when `docs/STATUS.md` does not say the same numbers, when a README does not link the documents or when a document holds a date or a private reference. `docs/SCOPE.md`, `docs/STATUS.md` and `docs/NOT_YET.md` are rewritten to the same shape and the eight READMEs link the five documents.
- The shared workflow checker (`tools/workflow_hygiene.py`) is the current one of the documentation hub: the filters under a trigger (branches, paths, types) are no longer read as events.

## [0.0.4] - Files with a byte order mark and stricter settings

- **A test fixes the known value of the hash of every operation of a fixed history:** until now the tests compared two calculations of the same code, so an accidental change of the order of the fields or of the way the content is written would have changed every hash that was ever quoted without a test failing. The test writes the expected hash of a fixed case.

- **The threat model says what the code already does:** the rows of `docs/THREAT_MODEL.md` that have a mitigation in the code and a test for it are marked `partial` and name the tests and what is still not covered; the rows without either stay `planned`.

- **A finding says where its operation is, and `compare` also compares the named states:** `Finding` has a new field `index` (the place of the operation in the list, whatever number it carries; the text of `check` adds `(position N)` when the number does not match), `Divergence` has `states_differ`, and `compare` lists `state differs: NAME` and exits with 1 when two histories with the same operations name different states. Tests cover it.
- **Simulation mode:** add `src/simulation.rs`, a host twin of the design tool: a seeded producer of operations (the same seed gives the same history), five injectable faults (changed content, missing operation, dangling state, use after deletion, operation without a kind), a recovery that keeps the longest clean prefix and a producer that resumes from a recovered history. Nine deterministic tests cover them. The manifest now says `evidence: simulator`; nothing has run against a real design tool.
- **A history file saved with the byte order mark is read:** a file that starts with the mark an editor of Windows writes is read like one without it; a mark in front of something that is not an object is still refused.
- **The check names a state with an empty name:** `PHOENIX-DHIS-005` is reported for a named state whose name is empty or only blanks, whatever operation it points to.
- **The settings refuse a kind that creates and deletes, and a limit of zero bytes:** `create_kind` and `delete_kind` with the same name, or `max_file_bytes = 0`, are a bad value of their line (the two kinds can still be swapped).

## [0.0.3] - Split CI with a build cache and a pinned Rust toolchain

- **The shared validation tools are updated:** the validator also runs the workflow and lessons checks of the suite with their latest rules, including a check to run before every push.
- **The CI validation checks the workflows and the lessons of past CI failures against a baseline:** `tools/workflow_hygiene.py` and `tools/lessons_lint.py` (copies of the shared tools) run in the validation, and only findings that are not in `tools/workflow_hygiene_baseline.json` and `tools/lessons_lint_baseline.json` fail it, so what exists today stays as it is and a new one is caught. `python tools/workflow_hygiene.py --root . --detail` and `python tools/lessons_lint.py --repo .` list the findings.
- **The validation of the CI is the reusable one of the documentation hub:** the job `validate` calls `validate.yml` of EH3D-DOCS (pinned by commit) and the check of the CHANGELOG is a job of its own.
- **The Rust jobs keep a cache of the build:** `rust.yml` uses `Swatinem/rust-cache`, pinned by its commit, after the installation of Rust, so a run that changes little does not build the dependencies again.
- **The CI is split in two workflows:** the validation of the repository (manifest, documentation, pictures, tools) stays in `ci.yml` and the Rust jobs move to `rust.yml`, which does not run for a change that only touches Markdown files or pictures, so a change of the documentation no longer builds the code on two systems. The names of the jobs are the same.
- **The Rust toolchain is pinned:** `rust-toolchain.toml` fixes the version of Rust (the same one in every repository of the suite) with `rustfmt` and `clippy`, the workflows install that version and not `stable`, so a new release of Rust cannot turn the CI red by itself.

## [0.0.2] - First release: the library, the command line, the stable error codes and the tests

- **Brand:** Add the application icon and the logos of the program.
- **Shared checks updated:** the validator also compares the badge and the Version row of the README with the manifest, fails when one of its checks cannot run, and the CHANGELOG step of the workflow reads the base branch from the environment.

- Add the library: operations keyed by the stable identity of an object and chained by SHA-256, named states, a serialisation that gives the same bytes for the same content, the comparison of two histories from where they separate and the search of the first bad operation by halving.
- Report, with stable codes `PHOENIX-DHIS-001` to `PHOENIX-DHIS-004`: a broken chain, an operation without a kind or an object, a state that points to no operation and a reference to an object deleted earlier.
- Add the command line (`check`, `log`, `compare`) and a settings file. Run format, lints and tests of the Rust code on Linux and Windows in the CI.
- **The workflows are hardened:** every action is pinned by its commit with its version in a comment, and the checkouts keep no credentials.

## [0.0.1] - The base of the repository

- **The base that every repository of the suite has:** the manifest, the README files in eight languages, this changelog, the CI workflow, the issue and pull-request templates, and the shared checks of EH3D-DOCS (the repository check and the drawers of the two README pictures).
- **A planned project, described honestly:** the scope, the requirements (all planned), the relations with other repositories, the threat model, the decisions that apply and the rules for writing code are in `docs/`; there is no code yet.
