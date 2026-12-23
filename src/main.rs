// =============================================================================
// EH3D-DESIGN-HISTORY - src/main.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! Command line of EH3D-DESIGN-HISTORY.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = eh3d_design_history::cli::run_in(
        eh3d_design_history::texts::Lang::from_env(),
        &args,
        &mut std::io::stdout(),
        &mut std::io::stderr(),
    );
    std::process::exit(code);
}
