<!-- =============================================================================
EH3D-DESIGN-HISTORY
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_DESIGN_HISTORY_BANNER.svg" alt="EH3D-DESIGN-HISTORY banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-DESIGN-HISTORY

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | 🇵🇹 <b>Português</b></p>

### EH3D-DESIGN-HISTORY: o histórico semântico de um projeto: operações encadeadas por hash, estados com nome e a comparação de dois históricos. Código inicial.

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Markdown%20%2B%20Python-blue.svg" alt="Markdown and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-178-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Verificação de honestidade - o que corre hoje:** uma biblioteca Rust e uma linha de comandos que leem um histórico de operações (cada uma com a identidade estável de um objeto e encadeada à anterior por um SHA-256), encontram uma alteração no passado, um estado que não aponta para nada e uma referência a um objeto apagado, mostram o registo e comparam dois históricos a partir do ponto em que se separam. A biblioteca também pode encontrar a primeira operação má por bisseção. Tudo correu apenas com dados feitos pelos próprios testes. Também deduz as operações de duas revisões de um projeto real (um ficheiro `.eh3d` da suite ou um projeto PHOENIX-CAD), com as gravações registadas pelos programas, e compara dois estados com nome pelo seu efeito líquido; a linha de comandos fala oito idiomas. Os componentes, redes, pistas e outras entradas de uma placa e de um esquema do PHOENIX-PCB também são comparados pelos seus identificadores; isto foi experimentado na placa de um projeto de teste e em JSON escrito a partir dela, não numa placa gravada pelo PHOENIX-PCB. O que não existe: um registo de operações escrito pela ferramenta de projeto edição a edição (só se comparam revisões guardadas), a comparação por significado dos programas que não o PHOENIX-CAD e o PHOENIX-PCB (os seus ficheiros são comparados por hash) e a ligação com a diferença visual do servidor.

---

> **Estado de segurança (safety) e de segurança informática:** este repositório está nos primeiros passos e não é um sistema de segurança (safety). Nada do que está escrito aqui substitui os limites, os bloqueios e a paragem de emergência da máquina e do seu controlador.

## 📋 Num relance

| | |
|---|---|
| Versão | `0.1.1` |
| Maturidade | Estrutura inicial |
| Testes | 178 |
| Tecnologias | Rust, Python 3.10+ |
| Em hardware real | Ainda não executado em hardware |

**Ir para:** [Visão geral](#-visão-geral) · [Arquitetura](#-arquitetura) · [Início rápido](#-início-rápido) · [Testes](#-testes) · [Estrutura do repositório](#-estrutura-do-repositório) · [Projetos relacionados](#-projetos-relacionados)

## 🚦 Estado do projeto

Cada linha é uma parte deste repositório e a luz diz até onde chega hoje. É escrita com o que o repositório consegue demonstrar (testes, compilações, execuções), não com o que está previsto.

🟢 Feito e verificado · 🟡 Funciona, com limites conhecidos · 🟠 Feito a meio ou ainda por verificar · 🔴 Por fazer ou a não funcionar

| Área | Estado | O que significa aqui |
|---|---|---|
| Verificações do repositório | 🟡 | A verificação do repositório, a das imagens e os 68 testes da base correm na CI e passam. |
| Testes | 🟡 | Os 115 testes do código Rust e os 68 da base passam num computador. Usam apenas dados feitos pelos próprios testes. Incluem uma simulação com semente fixa da ferramenta de desenho que produz as operações, com falhas injetadas e recuperação. |
| Hardware real | 🟠 | Não foi executado em nenhuma máquina nem placa: nada aqui foi experimentado em hardware. |
| Função planeada | 🟠 | Escrito: operações com a identidade do objeto, a cadeia de hashes, os estados com nome, o aviso de referências a objetos apagados, as operações deduzidas de duas revisões guardadas de um projeto real, a comparação de dois históricos e de dois estados com nome, a procura da primeira operação má e uma serialização que dá os mesmos bytes para o mesmo conteúdo. Por escrever: a comparação por significado de programas que não o PHOENIX-CAD e o PHOENIX-PCB e a ligação com a diferença visual. |
| Requisitos | 🟠 | Dos 29 requisitos, 22 estão implementados, 6 em protótipo e 1 planeado; nenhum está validado e os ficheiros de projeto reais dos testes foram escritos pelos programas a partir dos seus próprios exemplos. |

## 🎯 Visão geral

* **O que existe:** uma biblioteca e uma linha de comandos, sem janela, que leem um histórico, verificam-no (`check`), mostram-no (`log`), comparam dois históricos (`compare`), mostram o que difere entre duas revisões de um projeto (`diff`), acrescentam a um histórico as operações entre elas (`record`) e comparam dois estados com nome (`between`). **Planeado:** a comparação por significado de mais programas e um tipo de tarefa do servidor.

## 🧩 Papel no EH3D

EH3D-DESIGN-HISTORY faz parte da família PHOENIX da EH3D Fabrication Suite. O que fará, o que ainda não fará, os seus requisitos e as suas relações com outros repositórios estão escritos na pasta `docs/`.

## 🏛️ Arquitetura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitetura de EH3D-DESIGN-HISTORY: quem o usa, o que contém e de que depende" width="100%">
</p>

Como as partes deste repositório se encaixam: quem o usa, o que contém e de que depende. A imagem é desenhada a partir de `docs/architecture.json` e verificada com o código.

## 🚀 Início rápido

Precisa de Python 3.10 ou superior para as verificações e de uma cadeia de ferramentas Rust para o código. O repositório EH3D-COMMON tem de estar clonado ao lado deste: os crates partilhados são lidos de lá por caminho.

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

## 🧪 Testes

O código tem 115 testes (`cargo test`) e a base tem 68 (`python -I -m unittest discover -s tools -p "test_*.py"`); todos passam num computador. A CI executa a verificação do repositório, a das imagens, os testes da base e, para o código Rust, a verificação do formato, o clippy com os avisos tratados como erros e os testes em Linux e Windows.

## 🏗️ Compilação e publicação

A versão vive no ficheiro `VERSION` e em `eh3d.project.json`, e cada versão tem a sua entrada em [CHANGELOG.md](CHANGELOG.md). `cargo build --release` compila a biblioteca e o programa `eh3d-design-history`; as versões são publicadas no GitHub.

## 📂 Estrutura do repositório

<p align="center">
  <img src="images/repository-structure.svg" alt="Estrutura do repositório EH3D-DESIGN-HISTORY" width="100%">
</p>

<details>
<summary>Versão em texto da árvore</summary>

```text
EH3D-DESIGN-HISTORY/
├── docs/
│   ├── architecture.json structure.json         os dados das duas imagens
│   ├── SCOPE.md REQUIREMENTS.md                 o âmbito e o registo de requisitos com o teste de cada um
│   ├── DEPENDENCIES.md THREAT_MODEL.md          relações com outros repositórios e modelo de ameaças
│   ├── DECISIONS.md STATUS.md                   decisões que se aplicam aqui e estado honesto
│   ├── NOT_YET.md RULES.md                      ideias para mais tarde e regras para escrever código
│   ├── SUITE_FLOW.md                            um projeto de exemplo através de cinco programas
│   └── adr/                                     os registos das decisões aceites
├── AGENTS.md                                    regras para quem altera o repositório
├── src/                                         a biblioteca e a linha de comandos
├── tests/                                       testes, entre eles requisitos e fluxo
├── Cargo.toml Cargo.lock deny.toml              pacote Rust e política das dependências
├── rust-toolchain.toml                          a toolchain de Rust fixada
├── tools/                                       a verificação do repositório, os seus testes e as ferramentas das imagens
├── images/                                      banner e as imagens de Arquitetura e Estrutura do repositório
├── .github/                                     fluxos de CI e do painel, modelos de issues e pull requests
├── eh3d.project.json                            manifesto: versão, papel, maturidade e comando de compilação
├── VERSION                                      a versão do repositório
├── CHANGELOG.md                                 o que mudou em cada versão
├── SECURITY.md SUPPORT.md                       como comunicar uma vulnerabilidade e onde perguntar
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   como contribuir, o código de conduta e a licença
```

</details>

## 🗺️ Roteiro e limites conhecidos

**Limites conhecidos hoje**

* Código inicial: os ficheiros de projeto reais que leu foram escritos pelo PHOENIX-CAD a partir do seu próprio exemplo; as operações são deduzidas de revisões guardadas, por isso o que foi feito e desfeito entre duas gravações não se vê.
* O desenho mecânico do PHOENIX-CAD é lido objeto a objeto nas versões de formato 1 a 8; um formato mais recente, ou um texto não compreendido, é comparado como um só bloco e `diff` e `record` avisam com `PHOENIX-DHIS-006`. Os esboços, as variantes e os outros domínios de um projeto são cada um um objeto.

**A seguir**

* Esperar que os contratos de que este projeto depende sejam aceites (ver `docs/DEPENDENCIES.md`), escrever depois a primeira versão com testes e substituir as linhas de estado por resultados reais.

## 🌍 Idiomas

O README e os textos existem em inglês, espanhol, francês, italiano, alemão, chinês, japonês e português europeu.

## 🔗 Projetos relacionados

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS): o mapa da suite, a sua arquitetura, as convenções e as verificações partilhadas
* Relações planeadas, ainda por construir (EH3D-PHOENIX-PCB, EH3D-COMMON, EH3D-SERVER): ver [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 Documentação

* [As convenções da suite](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [Registo de alterações](CHANGELOG.md)
* [Âmbito](docs/SCOPE.md): para que serve o programa, o que não fará e o que nunca decide.
* [Requisitos](docs/REQUIREMENTS.md): o registo das capacidades, o estado de cada uma e o teste que a mostra.
* [Estado](docs/STATUS.md): o que existe, o que falta e o que continua em aberto.
* [Ainda não](docs/NOT_YET.md): boas ideias que ficam fora desta versão.
* [Fluxo entre os programas](docs/SUITE_FLOW.md): um projeto de exemplo através de cinco programas da suite, passo a passo.
* [Regras para alterar o repositório](AGENTS.md): as regras para quem altera o repositório.

## 🤝 Contribuir e comunidade

* Antes de um pull request, execute `python -I tools/ci_validate.py` e os testes da base: tudo tem de passar. Consulte [CONTRIBUTING.md](CONTRIBUTING.md) e o [código de conduta](CODE_OF_CONDUCT.md).
* O README existe em oito idiomas: uma alteração ao texto faz-se nos oito ficheiros, e as duas imagens são desenhadas a partir de `docs/architecture.json` e `docs/structure.json` com `tools/make_architecture.py` e `tools/make_structure.py`.
* Comunique uma vulnerabilidade em privado: [SECURITY.md](SECURITY.md). Perguntas, ideias e relatórios: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENÇA

Software: GPL-3.0-or-later. Ver [LICENSE](LICENSE). Os projetos de hardware da suite usam a CERN OHL-S.
