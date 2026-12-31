<!-- =============================================================================
EH3D-DESIGN-HISTORY
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_DESIGN_HISTORY_BANNER.svg" alt="EH3D-DESIGN-HISTORY banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-DESIGN-HISTORY

<p align="center">🇺🇸 <b>English</b> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-DESIGN-HISTORY: the semantic history of a design: operations chained by hash, named states and the comparison of two histories. Early code.

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Markdown%20%2B%20Python-blue.svg" alt="Markdown and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-178-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.0-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Honesty check - what actually runs today:** a Rust library and a command line that read a history of operations (each one keyed by the stable identity of an object and chained to the previous one by a SHA-256), find a change in the past, a state that points nowhere and a reference to an object that was deleted, print the log and compare two histories from the point where they separate. The library can also find the first bad operation by halving. All of it has run only on data made by its own tests. It also derives the operations from two revisions of a real project (a `.eh3d` file of the suite or a PHOENIX-CAD project), with the saves the programs logged, and compares two named states by their net effect; the command line speaks eight languages. The components, nets, tracks and other entries of a PHOENIX-PCB board and schematic are also compared by their identifiers; this has been tried on the board of a test project and on JSON written after it, not on a board saved by PHOENIX-PCB. What does not exist: an operation log written by the design tool edit by edit (only saved revisions are compared), the comparison by meaning of the programs other than PHOENIX-CAD and PHOENIX-PCB (their files are compared by hash) and the link with the visual difference of the server.

---

> **Safety and security status:** this repository is at its first steps and is not a safety system. Nothing written here replaces the limits, interlocks and emergency stop of the machine and its controller.

## 📋 At a glance

| | |
|---|---|
| Version | `0.1.0` |
| Maturity | Scaffolding |
| Tests | 178 |
| Stack | Rust, Python 3.10+ |
| On real hardware | Not run on hardware yet |

**Jump to:** [Overview](#-overview) · [Architecture](#-architecture) · [Quick start](#-quick-start) · [Testing](#-testing) · [Repository Structure](#-repository-structure) · [Related Projects](#-related-projects)

## 🚦 Project status

Each line is one part of this repository and the light says how far it is today. It is written from what the repository can show (tests, builds, runs), not from what is planned.

🟢 Done and verified · 🟡 Works, with known limits · 🟠 Partly done or not verified yet · 🔴 Not done or not working

| Area | State | What it means here |
|---|---|---|
| Repository checks | 🟡 | The repository check, the check of the pictures and the 68 tests of the base run in CI and pass. |
| Tests | 🟡 | 110 tests of the Rust code and the 68 of the base pass on a computer. They use only data made by the tests themselves. They include a seeded simulation of the design tool that produces the operations with injected faults and recovery. |
| Real hardware | 🟠 | Not run on any machine or board: nothing here has been tried on hardware. |
| Planned function | 🟠 | Written: operations keyed by object identity, the hash chain, named states, the report of references to deleted objects, the operations derived from two saved revisions of a real project, the comparison of two histories and of two named states, the search of the first bad operation and a serialisation that gives the same bytes for the same content. Not written: the comparison by meaning of programs other than PHOENIX-CAD and PHOENIX-PCB and the link with the visual difference. |
| Requirements | 🟠 | Of the 29 requirements, 22 are implemented, 6 are at prototype and 1 is planned; none is validated, and the real project files used in the tests were written by the programs from their own examples. |

## 🎯 Overview

* **What exists:** a library and a command line, without a window, that read a history, check it (`check`), print it (`log`), compare two histories (`compare`), show what differs between two revisions of a project (`diff`), add the operations between them to a history (`record`) and compare two named states (`between`). **Planned:** the comparison by meaning of more programs and a kind of server task.

## 🧩 Role in EH3D

EH3D-DESIGN-HISTORY is part of the PHOENIX family of the EH3D Fabrication Suite. What it will do, what it will not do yet, its requirements and its relations with other repositories are written in the `docs/` folder.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-DESIGN-HISTORY architecture: who uses it, what it holds and what it depends on" width="100%">
</p>

How the parts of this repository fit together: who uses it, what it holds and what it depends on. The picture is drawn from `docs/architecture.json` and checked against the code.

## 🚀 Quick start

You need Python 3.10 or newer for the checks and a Rust toolchain for the code. The repository EH3D-COMMON must be cloned beside this one: the shared crates are taken from it by path.

```bash
cargo build --release
cargo test
cargo run -- check <history.json>
cargo run -- diff <before.eh3d> <after.eh3d>
cargo run -- record - <project.eh3d> --name first --out history.json
cargo run -- between history.json first <state>
python -I tools/ci_validate.py
python -I tools/make_architecture.py --check
python -I tools/make_structure.py --check --readmes
python -I -m unittest discover -s tools -p "test_*.py"
```

## 🧪 Testing

The code has 110 tests (`cargo test`) and the base has 68 (`python -I -m unittest discover -s tools -p "test_*.py"`); all pass on a computer. The CI runs the repository check, the check of the pictures, the tests of the base and, for the Rust code, the format check, clippy with warnings as errors and the tests on Linux and Windows.

## 🏗️ Build & Release

The version lives in the `VERSION` file and in `eh3d.project.json`, and each version has its entry in [CHANGELOG.md](CHANGELOG.md). `cargo build --release` builds the library and the `eh3d-design-history` program; releases are published on GitHub.

## 📂 Repository Structure

<p align="center">
  <img src="images/repository-structure.svg" alt="Repository structure of EH3D-DESIGN-HISTORY" width="100%">
</p>

<details>
<summary>Text version of the tree</summary>

```text
EH3D-DESIGN-HISTORY/
├── docs/
│   ├── architecture.json structure.json         the data of the two pictures
│   ├── SCOPE.md REQUIREMENTS.md                 the scope, and the register of requirements with the test of each
│   ├── DEPENDENCIES.md THREAT_MODEL.md          relations with other repositories and the threat model
│   ├── DECISIONS.md STATUS.md                   decisions that apply here and the honest status
│   ├── NOT_YET.md RULES.md                      ideas left for later and rules for writing code
│   ├── SUITE_FLOW.md                            one example project through five programs
│   └── adr/                                     the accepted decision records
├── AGENTS.md                                    rules for anyone who changes the repository
├── src/                                         the library and the command line
├── tests/                                       tests, among them requirements and the flow
├── Cargo.toml Cargo.lock deny.toml              Rust package and policy of the dependencies
├── rust-toolchain.toml                          the pinned Rust toolchain
├── tools/                                       the repository check, its tests and the picture tools
├── images/                                      banner and the Architecture and Repository Structure pictures
├── .github/                                     CI and dashboard workflows, issue and pull-request templates
├── eh3d.project.json                            manifest: version, role, maturity and build command
├── VERSION                                      the version of the repository
├── CHANGELOG.md                                 what changed in each version
├── SECURITY.md SUPPORT.md                       how to report a vulnerability and where to ask
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   how to contribute, the code of conduct and the licence
```

</details>

## 🗺️ Roadmap & Known limits

**Known limits today**

* Early code: the real project files it has read were written by PHOENIX-CAD from its own example; the operations are derived from saved revisions, so what was done and undone between two saves is not seen.
* The mechanical design of PHOENIX-CAD is read object by object in its format versions 1 to 8; a newer format, or text that is not understood, is compared as one block and `diff` and `record` warn with `PHOENIX-DHIS-006`. Sketches, variants and the other domains of a project are each one object.

**Next**

* Wait until the contracts this project depends on are accepted (see `docs/DEPENDENCIES.md`), then write the first version with tests and replace the status rows with real results.

## 🌍 Languages

README and texts exist in English, Spanish, French, Italian, German, Chinese, Japanese and European Portuguese.

## 🔗 Related Projects

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS): the map of the suite, its architecture, the conventions and the shared checks
* Planned relations, not built yet (EH3D-PHOENIX-PCB, EH3D-COMMON, EH3D-SERVER): see [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 Documentation

* [The conventions of the suite](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [Changelog](CHANGELOG.md)
* [Scope](docs/SCOPE.md): what the program is for, what it will not do and what it never decides.
* [Requirements](docs/REQUIREMENTS.md): the register of capabilities, the state of each and the test that shows it.
* [Status](docs/STATUS.md): what exists, what is missing and what is still open.
* [Not yet](docs/NOT_YET.md): good ideas that are left out of this version.
* [Flow between the programs](docs/SUITE_FLOW.md): one example project through five programs of the suite, step by step.
* [Rules for changing the repository](AGENTS.md): the rules for anyone who changes the repository.

## 🤝 Contributing & Community

* Before a pull request run `python -I tools/ci_validate.py` and the tests of the base: all must pass. See [CONTRIBUTING.md](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md).
* The README exists in eight languages: a change to the text is made in all eight files, and the two pictures are drawn from `docs/architecture.json` and `docs/structure.json` by `tools/make_architecture.py` and `tools/make_structure.py`.
* Report a vulnerability privately: [SECURITY.md](SECURITY.md). Questions, ideas and reports: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTHOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENSE

Software: GPL-3.0-or-later. See [LICENSE](LICENSE). Hardware designs of the suite use CERN OHL-S.
