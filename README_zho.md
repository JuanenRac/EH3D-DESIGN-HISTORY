<!-- =============================================================================
EH3D-DESIGN-HISTORY
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_DESIGN_HISTORY_BANNER.svg" alt="EH3D-DESIGN-HISTORY banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-DESIGN-HISTORY

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | 🇨🇳 <b>中文</b> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-DESIGN-HISTORY：设计的语义历史：用哈希链接的操作、命名状态以及两份历史的比较。早期代码。

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Markdown%20%2B%20Python-blue.svg" alt="Markdown and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-178-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**诚实性核对 - 今天真正能运行的内容：** 一个 Rust 库和一个命令行，读取操作历史（每个操作带有对象的稳定身份，并用 SHA-256 与前一个操作链接），找出对过去的改动、不指向任何操作的状态以及对已删除对象的引用，输出日志，并从两份历史分开的地方开始比较。库还能用二分法找到第一个出错的操作。所有这些只用自身测试生成的数据运行过。它还能根据实际项目的两个版本（套件的 `.eh3d` 文件或 PHOENIX-CAD 项目）以及程序记录的保存信息推导出操作，并按净效果比较两个命名状态；命令行支持八种语言。PHOENIX-PCB 电路板和原理图中的元件、网络、走线等条目也按各自的标识符进行比较；这只在一个测试项目的电路板和照其编写的 JSON 上试过，没有在 PHOENIX-PCB 保存的电路板上试过。尚不存在：由设计工具逐次编辑写入的操作日志（只能比较已保存的版本）、PHOENIX-CAD 和 PHOENIX-PCB 以外程序的按含义比较（它们的文件按哈希比较），以及与服务器可视化差异的连接。

---

> **安全（safety）与信息安全现状：** 本仓库刚刚起步，不是安全系统（safety）。这里写的任何内容都不能取代机器及其控制器的限位、联锁和急停。

## 📋 速览

| | |
|---|---|
| 版本 | `0.1.1` |
| 成熟度 | 脚手架 |
| 测试 | 178 |
| 技术栈 | Rust, Python 3.10+ |
| 真实硬件 | 尚未在硬件上运行 |

**跳转到：** [概述](#-概述) · [架构](#-架构) · [快速开始](#-快速开始) · [测试](#-测试) · [仓库结构](#-仓库结构) · [相关项目](#-相关项目)

## 🚦 项目状态

每一行是本仓库的一个部分，灯号表示它今天做到了哪一步。内容依据仓库能够展示的证据（测试、构建、运行），而不是计划。

🟢 已完成并验证 · 🟡 可用，有已知限制 · 🟠 部分完成或尚未验证 · 🔴 未完成或不可用

| 领域 | 状态 | 在这里的含义 |
|---|---|---|
| 仓库检查 | 🟡 | 仓库检查、图片检查以及基础部分的 68 个测试都在 CI 中运行并通过。 |
| 测试 | 🟡 | Rust 代码的 115 个测试和基础部分的 68 个测试在计算机上通过。它们只使用测试自己生成的数据。其中包括对产生操作的设计工具的固定种子模拟，含注入故障与恢复。 |
| 真实硬件 | 🟠 | 没有在任何机器或电路板上运行过：这里没有任何内容在硬件上试过。 |
| 计划的功能 | 🟠 | 已编写：带对象身份的操作、哈希链、命名状态、对已删除对象引用的报告、从实际项目两个已保存版本推导的操作、两份历史及两个命名状态的比较、查找第一个出错的操作，以及相同内容得到相同字节的序列化。未编写：PHOENIX-CAD 和 PHOENIX-PCB 以外程序的按含义比较和与可视化差异的连接。 |
| 需求 | 🟠 | 在 29 项需求中，22 项已实现，6 项处于原型阶段，1 项仅为计划；没有一项已验证，测试中的真实项目文件由程序根据自身示例写出。 |

## 🎯 概述

* **已有内容：** 一个无窗口的库和命令行，读取历史、检查它（`check`）、显示它（`log`）、比较两份历史（`compare`）、显示项目两个版本的差异（`diff`）、把两者之间的操作加入历史（`record`）并比较两个命名状态（`between`）。**计划中：** 更多程序的按含义比较，以及一种服务器任务。

## 🧩 在 EH3D 中的角色

EH3D-DESIGN-HISTORY 是 EH3D Fabrication Suite 的 PHOENIX 系列的一部分。它将做什么、暂时不做什么、需求以及与其他仓库的关系都写在 `docs/` 文件夹中。

## 🏛️ 架构

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-DESIGN-HISTORY 的架构：谁在使用、包含什么、依赖什么" width="100%">
</p>

本仓库各部分如何协作：谁在使用它、它包含什么、它依赖什么。图片由 `docs/architecture.json` 绘制，并与代码核对。

## 🚀 快速开始

检查需要 Python 3.10 或更高版本，代码需要 Rust 工具链。必须把仓库 EH3D-COMMON 克隆到本仓库旁边：共享的 crate 通过路径从那里引用。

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

## 🧪 测试

代码有 115 个测试（`cargo test`），基础部分有 68 个（`python -I -m unittest discover -s tools -p "test_*.py"`）；全部在计算机上通过。CI 运行仓库检查、图片检查、基础部分的测试，并对 Rust 代码在 Linux 和 Windows 上运行格式检查、把警告当作错误的 clippy 以及测试。

## 🏗️ 构建与发布

版本号位于 `VERSION` 文件和 `eh3d.project.json`，每个版本在 [CHANGELOG.md](CHANGELOG.md) 中都有条目。`cargo build --release` 构建库和 `eh3d-design-history` 程序；版本发布在 GitHub 上。

## 📂 仓库结构

<p align="center">
  <img src="images/repository-structure.svg" alt="EH3D-DESIGN-HISTORY 的仓库结构" width="100%">
</p>

<details>
<summary>目录树的文本版</summary>

```text
EH3D-DESIGN-HISTORY/
├── docs/
│   ├── architecture.json structure.json         两张图的数据
│   ├── SCOPE.md REQUIREMENTS.md                 范围，以及带有各项测试的需求登记表
│   ├── DEPENDENCIES.md THREAT_MODEL.md          与其他仓库的关系和威胁模型
│   ├── DECISIONS.md STATUS.md                   适用的决策和如实的状态
│   ├── NOT_YET.md RULES.md                      留待以后的想法和编写代码的规则
│   ├── SUITE_FLOW.md                            一个示例项目经过五个程序
│   └── adr/                                     已接受的决策记录
├── AGENTS.md                                    修改仓库的人需遵守的规则
├── src/                                         库和命令行
├── tests/                                       测试，包括需求和程序间流程
├── Cargo.toml Cargo.lock deny.toml              Rust 包与依赖策略
├── rust-toolchain.toml                          固定的 Rust 工具链
├── tools/                                       仓库检查、其测试以及图片工具
├── images/                                      横幅图以及架构和仓库结构图片
├── .github/                                     CI 与仪表板工作流、Issue 和 PR 模板
├── eh3d.project.json                            清单：版本、角色、成熟度和构建命令
├── VERSION                                      仓库的版本
├── CHANGELOG.md                                 每个版本的变更
├── SECURITY.md SUPPORT.md                       如何报告漏洞及在哪里提问
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   参与贡献、行为准则和许可证
```

</details>

## 🗺️ 路线图与已知限制

**目前已知的限制**

* 早期代码：读取过的真实项目文件由 PHOENIX-CAD 根据自身示例写出；操作由已保存的版本推导，两次保存之间做过又撤销的内容看不到。
* PHOENIX-CAD 的机械设计在格式版本 1 到 8 中逐个对象读取；更新的格式或无法理解的文本作为整体比较，`diff` 和 `record` 会给出 `PHOENIX-DHIS-006` 警告。草图、变体以及项目的其他域各为一个对象。

**下一步**

* 等待本项目所依赖的契约被接受（见 `docs/DEPENDENCIES.md`），然后编写带测试的第一个版本，并用真实结果替换状态行。

## 🌍 语言

README 和文本提供英语、西班牙语、法语、意大利语、德语、汉语、日语和欧洲葡萄牙语版本。

## 🔗 相关项目

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS)：套件地图、架构、约定和共享检查
* 计划中的关系，尚未构建（EH3D-PHOENIX-PCB, EH3D-COMMON, EH3D-SERVER）：见 [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 文档

* [套件的约定](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [变更日志](CHANGELOG.md)
* [范围](docs/SCOPE.md)： 程序的用途、不做什么，以及永远不由它决定的事。
* [需求](docs/REQUIREMENTS.md)： 功能登记表、每项的状态以及证明它的测试。
* [状态](docs/STATUS.md)： 已有的、缺少的和仍未决定的。
* [暂不包含](docs/NOT_YET.md)： 本版本暂不包含的好想法。
* [程序之间的流程](docs/SUITE_FLOW.md)： 一个示例项目逐步经过套件的五个程序。
* [修改仓库的规则](AGENTS.md)： 修改本仓库的人需要遵守的规则。

## 🤝 参与贡献与社区

* 提交 pull request 之前运行 `python -I tools/ci_validate.py` 和基础部分的测试：必须全部通过。见 [CONTRIBUTING.md](CONTRIBUTING.md) 和[行为准则](CODE_OF_CONDUCT.md)。
* README 有八种语言：修改文字时要同步修改全部八个文件，两张图片由 `tools/make_architecture.py` 和 `tools/make_structure.py` 根据 `docs/architecture.json` 和 `docs/structure.json` 绘制。
* 请私下报告漏洞：[SECURITY.md](SECURITY.md)。问题、想法和报告：electrohobby3d@gmail.com（[SUPPORT.md](SUPPORT.md)）。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 许可证

软件：GPL-3.0-or-later。见 [LICENSE](LICENSE)。套件的硬件设计使用 CERN OHL-S。
