<!-- =============================================================================
EH3D-DESIGN-HISTORY
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_DESIGN_HISTORY_BANNER.svg" alt="EH3D-DESIGN-HISTORY banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-DESIGN-HISTORY

<p align="center"><a href="README.md">🇺🇸 English</a> | 🇪🇸 <b>Español</b> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-DESIGN-HISTORY: el historial semántico de un diseño: operaciones encadenadas por hash, estados con nombre y la comparación de dos historiales. Código inicial.

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Markdown%20%2B%20Python-blue.svg" alt="Markdown and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-178-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.0-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Comprobación de honestidad - lo que se ejecuta hoy:** una biblioteca de Rust y una línea de comandos que leen un historial de operaciones (cada una con la identidad estable de un objeto y encadenada a la anterior por un SHA-256), encuentran un cambio en el pasado, un estado que no apunta a nada y una referencia a un objeto que se borró, muestran el registro y comparan dos historiales desde el punto en que se separan. La biblioteca también puede encontrar la primera operación mala por bisección. Todo se ha ejecutado solo con datos hechos por sus propias pruebas. También deduce las operaciones de dos revisiones de un proyecto real (un archivo `.eh3d` de la suite o un proyecto de PHOENIX-CAD), con los guardados que anotaron los programas, y compara dos estados con nombre por su efecto neto; la línea de comandos habla ocho idiomas. Los componentes, redes, pistas y demás entradas de una placa y un esquema de PHOENIX-PCB también se comparan por sus identificadores; se ha probado con la placa de un proyecto de prueba y con JSON escrito según ella, no con una placa guardada por PHOENIX-PCB. Lo que no existe: un registro de operaciones escrito por la herramienta de diseño edición a edición (solo se comparan revisiones guardadas), la comparación por significado de los programas distintos de PHOENIX-CAD y PHOENIX-PCB (sus archivos se comparan por hash) y el enlace con la diferencia visual del servidor.

---

> **Estado de seguridad (safety) y de seguridad informática:** este repositorio está en sus primeros pasos y no es un sistema de seguridad (safety). Nada de lo escrito aquí sustituye los límites, los enclavamientos y la parada de emergencia de la máquina y de su controlador.

## 📋 De un vistazo

| | |
|---|---|
| Versión | `0.1.0` |
| Madurez | Andamiaje |
| Pruebas | 178 |
| Pila tecnológica | Rust, Python 3.10+ |
| En hardware real | Aún no se ha ejecutado en hardware |

**Ir a:** [Resumen](#-resumen) · [Arquitectura](#-arquitectura) · [Inicio rápido](#-inicio-rápido) · [Pruebas](#-pruebas) · [Estructura del repositorio](#-estructura-del-repositorio) · [Proyectos relacionados](#-proyectos-relacionados)

## 🚦 Estado del proyecto

Cada línea es una parte de este repositorio y la luz dice hasta dónde llega hoy. Se escribe con lo que el repositorio puede demostrar (pruebas, compilaciones, ejecuciones), no con lo previsto.

🟢 Hecho y verificado · 🟡 Funciona, con límites conocidos · 🟠 Hecho a medias o sin verificar · 🔴 Sin hacer o sin funcionar

| Área | Estado | Qué significa aquí |
|---|---|---|
| Comprobaciones del repositorio | 🟡 | La comprobación del repositorio, la de las imágenes y las 68 pruebas de la base se ejecutan en el CI y pasan. |
| Pruebas | 🟡 | Las 115 pruebas del código Rust y las 68 de la base pasan en un ordenador. Usan solo datos hechos por las propias pruebas. Incluyen una simulación con semilla fija de la herramienta de diseño que produce las operaciones, con fallos inyectados y recuperación. |
| Hardware real | 🟠 | No se ha ejecutado en ninguna máquina ni placa: nada de aquí se ha probado en hardware. |
| Función planificada | 🟠 | Escrito: operaciones con la identidad del objeto, la cadena de hashes, los estados con nombre, el aviso de referencias a objetos borrados, las operaciones deducidas de dos revisiones guardadas de un proyecto real, la comparación de dos historiales y de dos estados con nombre, la búsqueda de la primera operación mala y una serialización que da los mismos bytes para el mismo contenido. Sin escribir: la comparación por significado de programas distintos de PHOENIX-CAD y PHOENIX-PCB y el enlace con la diferencia visual. |
| Requisitos | 🟠 | De los 29 requisitos, 22 están implementados, 6 en prototipo y 1 planificado; ninguno está validado, y los archivos de proyecto reales de las pruebas los escribieron los programas a partir de sus propios ejemplos. |

## 🎯 Resumen

* **Lo que existe:** una biblioteca y una línea de comandos, sin ventana, que leen un historial, lo comprueban (`check`), lo muestran (`log`), comparan dos historiales (`compare`), muestran lo que difiere entre dos revisiones de un proyecto (`diff`), añaden al historial las operaciones entre ellas (`record`) y comparan dos estados con nombre (`between`). **Planificado:** la comparación por significado de más programas y un tipo de tarea del servidor.

## 🧩 Papel en EH3D

EH3D-DESIGN-HISTORY forma parte de la familia PHOENIX de la EH3D Fabrication Suite. Lo que hará, lo que todavía no hará, sus requisitos y sus relaciones con otros repositorios están escritos en la carpeta `docs/`.

## 🏛️ Arquitectura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitectura de EH3D-DESIGN-HISTORY: quién lo usa, qué contiene y de qué depende" width="100%">
</p>

Cómo encajan las partes de este repositorio: quién lo usa, qué contiene y de qué depende. La imagen se dibuja desde `docs/architecture.json` y se comprueba contra el código.

## 🚀 Inicio rápido

Necesitas Python 3.10 o superior para las comprobaciones y una cadena de herramientas de Rust para el código. El repositorio EH3D-COMMON debe estar clonado junto a este: las bibliotecas compartidas se toman de él por ruta.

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

## 🧪 Pruebas

El código tiene 115 pruebas (`cargo test`) y la base tiene 68 (`python -I -m unittest discover -s tools -p "test_*.py"`); todas pasan en un ordenador. El CI ejecuta la comprobación del repositorio, la de las imágenes, las pruebas de la base y, para el código Rust, la comprobación de formato, clippy con las advertencias como errores y las pruebas en Linux y Windows.

## 🏗️ Compilación y publicación

La versión vive en el archivo `VERSION` y en `eh3d.project.json`, y cada versión tiene su entrada en [CHANGELOG.md](CHANGELOG.md). `cargo build --release` compila la biblioteca y el programa `eh3d-design-history`; las versiones se publican en GitHub.

## 📂 Estructura del repositorio

<p align="center">
  <img src="images/repository-structure.svg" alt="Estructura del repositorio EH3D-DESIGN-HISTORY" width="100%">
</p>

<details>
<summary>Versión en texto del árbol</summary>

```text
EH3D-DESIGN-HISTORY/
├── docs/
│   ├── architecture.json structure.json         los datos de las dos imágenes
│   ├── SCOPE.md REQUIREMENTS.md                 el alcance y el registro de requisitos con la prueba de cada uno
│   ├── DEPENDENCIES.md THREAT_MODEL.md          relaciones con otros repositorios y modelo de amenazas
│   ├── DECISIONS.md STATUS.md                   decisiones que se aplican aquí y estado honesto
│   ├── NOT_YET.md RULES.md                      ideas para más adelante y reglas para escribir código
│   ├── SUITE_FLOW.md                            un proyecto de ejemplo a través de cinco programas
│   └── adr/                                     los registros de decisiones aceptadas
├── AGENTS.md                                    reglas para quien cambia el repositorio
├── src/                                         la biblioteca y la línea de comandos
├── tests/                                       pruebas, entre ellas requisitos y flujo
├── Cargo.toml Cargo.lock deny.toml              paquete de Rust y política de dependencias
├── rust-toolchain.toml                          la toolchain de Rust fijada
├── tools/                                       la comprobación del repositorio, sus pruebas y las herramientas de las imágenes
├── images/                                      banner y las imágenes de Arquitectura y Estructura del repositorio
├── .github/                                     flujos de CI y del panel, plantillas de issues y pull requests
├── eh3d.project.json                            manifiesto: versión, rol, madurez y comando de compilación
├── VERSION                                      la versión del repositorio
├── CHANGELOG.md                                 qué cambió en cada versión
├── SECURITY.md SUPPORT.md                       cómo informar de una vulnerabilidad y dónde preguntar
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   cómo contribuir, el código de conducta y la licencia
```

</details>

## 🗺️ Hoja de ruta y límites conocidos

**Límites conocidos hoy**

* Código inicial: los archivos de proyecto reales que ha leído los escribió PHOENIX-CAD desde su propio ejemplo; las operaciones se deducen de revisiones guardadas, así que lo hecho y deshecho entre dos guardados no se ve.
* El diseño mecánico de PHOENIX-CAD se lee objeto por objeto en las versiones de formato 1 a 8; un formato más nuevo, o un texto que no se entiende, se compara como un solo bloque y `diff` y `record` avisan con `PHOENIX-DHIS-006`. Los bocetos, las variantes y los demás dominios de un proyecto son cada uno un objeto.

**Siguiente**

* Esperar a que se acepten los contratos de los que depende este proyecto (véase `docs/DEPENDENCIES.md`), escribir después la primera versión con pruebas y sustituir las filas de estado por resultados reales.

## 🌍 Idiomas

El README y los textos existen en inglés, español, francés, italiano, alemán, chino, japonés y portugués de Portugal.

## 🔗 Proyectos relacionados

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS): el mapa de la suite, su arquitectura, las convenciones y las comprobaciones compartidas
* Relaciones planificadas, aún sin construir (EH3D-PHOENIX-PCB, EH3D-COMMON, EH3D-SERVER): véase [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 Documentación

* [Las convenciones de la suite](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [Registro de cambios](CHANGELOG.md)
* [Alcance](docs/SCOPE.md): para qué sirve el programa, qué no hará y qué no decide nunca.
* [Requisitos](docs/REQUIREMENTS.md): el registro de capacidades, el estado de cada una y la prueba que la muestra.
* [Estado](docs/STATUS.md): qué existe, qué falta y qué sigue abierto.
* [Todavía no](docs/NOT_YET.md): buenas ideas que quedan fuera de esta versión.
* [Flujo entre los programas](docs/SUITE_FLOW.md): un proyecto de ejemplo a través de cinco programas de la suite, paso a paso.
* [Reglas para cambiar el repositorio](AGENTS.md): las reglas para quien cambie el repositorio.

## 🤝 Contribuir y comunidad

* Antes de una pull request ejecuta `python -I tools/ci_validate.py` y las pruebas de la base: todo debe pasar. Consulta [CONTRIBUTING.md](CONTRIBUTING.md) y el [código de conducta](CODE_OF_CONDUCT.md).
* El README existe en ocho idiomas: un cambio en el texto se hace en los ocho archivos, y las dos imágenes se dibujan a partir de `docs/architecture.json` y `docs/structure.json` con `tools/make_architecture.py` y `tools/make_structure.py`.
* Informa de una vulnerabilidad en privado: [SECURITY.md](SECURITY.md). Preguntas, ideas e informes: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCIA

Software: GPL-3.0-or-later. Véase [LICENSE](LICENSE). Los diseños de hardware de la suite usan CERN OHL-S.
