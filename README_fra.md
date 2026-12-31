<!-- =============================================================================
EH3D-DESIGN-HISTORY
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_DESIGN_HISTORY_BANNER.svg" alt="EH3D-DESIGN-HISTORY banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-DESIGN-HISTORY

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | 🇫🇷 <b>Français</b> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-DESIGN-HISTORY : l'historique sémantique d'une conception : opérations chaînées par hash, états nommés et comparaison de deux historiques. Code initial.

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Markdown%20%2B%20Python-blue.svg" alt="Markdown and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-178-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.0-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Vérification d'honnêteté - ce qui tourne aujourd'hui :** une bibliothèque Rust et une ligne de commande qui lisent un historique d'opérations (chacune avec l'identité stable d'un objet et chaînée à la précédente par un SHA-256), trouvent un changement dans le passé, un état qui ne pointe sur rien et une référence à un objet supprimé, affichent le journal et comparent deux historiques à partir du point où ils se séparent. La bibliothèque peut aussi trouver la première opération fautive par dichotomie. Tout n'a tourné que sur des données faites par ses propres tests. Elle déduit aussi les opérations de deux révisions d'un projet réel (un fichier `.eh3d` de la suite ou un projet PHOENIX-CAD), avec les enregistrements notés par les programmes, et compare deux états nommés par leur effet net ; la ligne de commande parle huit langues. Les composants, liaisons, pistes et autres entrées d'une carte et d'un schéma PHOENIX-PCB sont aussi comparés par leurs identifiants ; cela a été essayé sur la carte d'un projet de test et sur du JSON écrit d'après elle, pas sur une carte enregistrée par PHOENIX-PCB. N'existent pas : un journal d'opérations écrit par l'outil de conception modification par modification (seules les révisions enregistrées sont comparées), la comparaison par le sens des programmes autres que PHOENIX-CAD et PHOENIX-PCB (leurs fichiers sont comparés par empreinte) et le lien avec la différence visuelle du serveur.

---

> **État de la sûreté et de la sécurité :** ce dépôt en est à ses premiers pas et n'est pas un système de sûreté. Rien de ce qui est écrit ici ne remplace les limites, les verrouillages et l'arrêt d'urgence de la machine et de son contrôleur.

## 📋 En un coup d'œil

| | |
|---|---|
| Version | `0.1.0` |
| Maturité | Échafaudage |
| Tests | 178 |
| Pile technique | Rust, Python 3.10+ |
| Sur du matériel réel | Pas encore exécuté sur du matériel |

**Aller à  :** [Présentation](#-présentation) · [Architecture](#-architecture) · [Démarrage rapide](#-démarrage-rapide) · [Tests](#-tests) · [Structure du dépôt](#-structure-du-dépôt) · [Projets liés](#-projets-liés)

## 🚦 État du projet

Chaque ligne est une partie de ce dépôt et le feu dit où elle en est aujourd'hui. Elle est écrite d'après ce que le dépôt peut montrer (tests, compilations, exécutions), pas d'après ce qui est prévu.

🟢 Fait et vérifié · 🟡 Fonctionne, avec des limites connues · 🟠 À moitié fait ou pas encore vérifié · 🔴 Pas fait ou ne fonctionne pas

| Domaine | État | Ce que cela veut dire ici |
|---|---|---|
| Contrôles du dépôt | 🟡 | Le contrôle du dépôt, celui des images et les 68 tests de la base tournent dans la CI et réussissent. |
| Tests | 🟡 | Les 110 tests du code Rust et les 68 de la base réussissent sur un ordinateur. Ils n'utilisent que des données faites par les tests eux-mêmes. Elles incluent une simulation à graine fixe de l'outil de conception qui produit les opérations, avec pannes injectées et reprise. |
| Matériel réel | 🟠 | Non exécuté sur une machine ni une carte : rien ici n'a été essayé sur du matériel. |
| Fonction prévue | 🟠 | Écrit : opérations avec l'identité de l'objet, la chaîne de hashes, les états nommés, le signalement des références à des objets supprimés, les opérations déduites de deux révisions enregistrées d'un projet réel, la comparaison de deux historiques et de deux états nommés, la recherche de la première opération fautive et une sérialisation qui donne les mêmes octets pour le même contenu. Non écrit : la comparaison par le sens des programmes autres que PHOENIX-CAD et PHOENIX-PCB et le lien avec la différence visuelle. |
| Exigences | 🟠 | Sur les 29 exigences, 22 sont mises en œuvre, 6 sont au stade de prototype et 1 est prévue ; aucune n'est validée, et les fichiers de projet réels des tests ont été écrits par les programmes à partir de leurs propres exemples. |

## 🎯 Présentation

* **Ce qui existe :** une bibliothèque et une ligne de commande, sans fenêtre, qui lisent un historique, le contrôlent (`check`), l'affichent (`log`), comparent deux historiques (`compare`), montrent les différences entre deux révisions d'un projet (`diff`), ajoutent à un historique les opérations entre elles (`record`) et comparent deux états nommés (`between`). **Prévu :** la comparaison par le sens d'autres programmes et un type de tâche du serveur.

## 🧩 Rôle dans EH3D

EH3D-DESIGN-HISTORY fait partie de la famille PHOENIX de l'EH3D Fabrication Suite. Ce qu'il fera, ce qu'il ne fera pas encore, ses exigences et ses relations avec d'autres dépôts sont décrits dans le dossier `docs/`.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="Architecture de EH3D-DESIGN-HISTORY : qui l'utilise, ce qu'il contient et de quoi il dépend" width="100%">
</p>

Comment les parties de ce dépôt s'articulent : qui l'utilise, ce qu'il contient et de quoi il dépend. L'image est dessinée à partir de `docs/architecture.json` et vérifiée par rapport au code.

## 🚀 Démarrage rapide

Il faut Python 3.10 ou plus récent pour les contrôles et une chaîne d'outils Rust pour le code. Le dépôt EH3D-COMMON doit être cloné à côté de celui-ci : les crates partagés y sont pris par chemin.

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

## 🧪 Tests

Le code a 110 tests (`cargo test`) et la base en a 68 (`python -I -m unittest discover -s tools -p "test_*.py"`) ; tous réussissent sur un ordinateur. La CI exécute le contrôle du dépôt, celui des images, les tests de la base et, pour le code Rust, la vérification du format, clippy avec les avertissements traités comme des erreurs et les tests sous Linux et Windows.

## 🏗️ Compilation et publication

La version se trouve dans le fichier `VERSION` et dans `eh3d.project.json`, et chaque version a son entrée dans [CHANGELOG.md](CHANGELOG.md). `cargo build --release` compile la bibliothèque et le programme `eh3d-design-history` ; les versions sont publiées sur GitHub.

## 📂 Structure du dépôt

<p align="center">
  <img src="images/repository-structure.svg" alt="Structure du dépôt EH3D-DESIGN-HISTORY" width="100%">
</p>

<details>
<summary>Version texte de l'arborescence</summary>

```text
EH3D-DESIGN-HISTORY/
├── docs/
│   ├── architecture.json structure.json         les données des deux images
│   ├── SCOPE.md REQUIREMENTS.md                 le périmètre et le registre des exigences avec le test de chacune
│   ├── DEPENDENCIES.md THREAT_MODEL.md          relations avec d'autres dépôts et modèle de menaces
│   ├── DECISIONS.md STATUS.md                   décisions applicables ici et état honnête
│   ├── NOT_YET.md RULES.md                      idées pour plus tard et règles d'écriture du code
│   ├── SUITE_FLOW.md                            un projet d'exemple à travers cinq programmes
│   └── adr/                                     les décisions acceptées
├── AGENTS.md                                    règles pour quiconque modifie le dépôt
├── src/                                         la bibliothèque et la ligne de commande
├── tests/                                       tests, dont les exigences et le flux
├── Cargo.toml Cargo.lock deny.toml              paquet Rust et politique des dépendances
├── rust-toolchain.toml                          la toolchain Rust épinglée
├── tools/                                       le contrôle du dépôt, ses tests et les outils des images
├── images/                                      bannière et images d'Architecture et de Structure du dépôt
├── .github/                                     workflows de CI et du tableau de bord, modèles d'issues et de pull requests
├── eh3d.project.json                            manifeste : version, rôle, maturité et commande de compilation
├── VERSION                                      la version du dépôt
├── CHANGELOG.md                                 ce qui a changé dans chaque version
├── SECURITY.md SUPPORT.md                       signaler une vulnérabilité et poser des questions
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   contribuer, code de conduite et licence
```

</details>

## 🗺️ Feuille de route et limites connues

**Limites connues aujourd'hui**

* Code initial : les fichiers de projet réels lus ont été écrits par PHOENIX-CAD à partir de son propre exemple ; les opérations sont déduites de révisions enregistrées, ce qui a été fait puis annulé entre deux enregistrements n'est pas vu.
* La conception mécanique de PHOENIX-CAD est lue objet par objet dans les versions de format 1 à 8 ; un format plus récent, ou un texte non compris, est comparé d'un seul bloc et `diff` et `record` avertissent avec `PHOENIX-DHIS-006`. Les esquisses, les variantes et les autres domaines d'un projet sont chacun un objet.

**Ensuite**

* Attendre l'acceptation des contrats dont dépend ce projet (voir `docs/DEPENDENCIES.md`), puis écrire la première version avec des tests et remplacer les lignes d'état par des résultats réels.

## 🌍 Langues

Le README et les textes existent en anglais, espagnol, français, italien, allemand, chinois, japonais et portugais européen.

## 🔗 Projets liés

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS) : la carte de la suite, son architecture, les conventions et les contrôles partagés
* Relations prévues, pas encore construites (EH3D-PHOENIX-PCB, EH3D-COMMON, EH3D-SERVER) : voir [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 Documentation

* [Les conventions de la suite](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [Journal des modifications](CHANGELOG.md)
* [Périmètre](docs/SCOPE.md): à quoi sert le programme, ce qu'il ne fera pas et ce qu'il ne décide jamais.
* [Exigences](docs/REQUIREMENTS.md): le registre des capacités, l'état de chacune et le test qui la montre.
* [État](docs/STATUS.md): ce qui existe, ce qui manque et ce qui reste ouvert.
* [Pas encore](docs/NOT_YET.md): de bonnes idées laissées de côté dans cette version.
* [Flux entre les programmes](docs/SUITE_FLOW.md): un projet d'exemple à travers cinq programmes de la suite, étape par étape.
* [Règles pour modifier le dépôt](AGENTS.md): les règles pour qui modifie le dépôt.

## 🤝 Contribuer et communauté

* Avant une pull request, exécutez `python -I tools/ci_validate.py` et les tests de la base : tout doit réussir. Voir [CONTRIBUTING.md](CONTRIBUTING.md) et le [code de conduite](CODE_OF_CONDUCT.md).
* Le README existe en huit langues : une modification du texte se fait dans les huit fichiers, et les deux images sont dessinées à partir de `docs/architecture.json` et `docs/structure.json` par `tools/make_architecture.py` et `tools/make_structure.py`.
* Signalez une vulnérabilité en privé : [SECURITY.md](SECURITY.md). Questions, idées et rapports : electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTEUR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCE

Logiciel : GPL-3.0-or-later. Voir [LICENSE](LICENSE). Les conceptions matérielles de la suite utilisent la CERN OHL-S.
