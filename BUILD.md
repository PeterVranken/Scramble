# Scramble - source and build recipe (GNU toolchain)

## Where the source is
Everything is in the `app` folder of the workspace. The game is one file: `src/main.rs`.
(Nothing was written to the read-only original folder.)

## What changes with the GNU toolchain
Rust target `x86_64-pc-windows-gnu` instead of `x86_64-pc-windows-msvc`. It needs no Visual Studio, but it needs a
linker. Two ways to get one:

### Option A (recommended for GitHub): MSYS2/MinGW-w64 gcc
1. Install Rust from https://rustup.rs
2. Install MinGW-w64 (e.g. MSYS2, then in the MSYS2 shell: `pacman -S mingw-w64-x86_64-gcc`) and put its `bin` folder
   (`C:\msys64\mingw64\bin`) on PATH. Check with `gcc --version`.
3. `rustup toolchain install stable-x86_64-pc-windows-gnu`
4. In the repository folder: `cargo +stable-x86_64-pc-windows-gnu build --release`
   (or keep `rust-toolchain.toml` in the repository and just run `cargo build --release`).
5. Run `target\release\scramble-game.exe`.

Files needed in the repository for option A:

- `Cargo.toml`, `Cargo.lock`, `src/main.rs`
- `rust-toolchain.toml` (selects the GNU toolchain automatically)
- `.gitignore`, `README.txt`, `BUILD.md`, `MECHANICS.md`, `mechanics.json`
Do NOT include `.cargo/config.toml` or `libs/` (see option B) - with a real gcc they are unnecessary and would break the build.

### Option B: no gcc installed (what was done on the original PC)
Uses Rust's bundled `rust-lld` linker. Needs these extra files in the repository:

- `rust-toolchain.toml`
- `.cargo/config.toml` (linker settings)
- `libs/libwinapi_shcore.a` (an empty stand-in archive, needed because the library's own file is a script that lld can't read)
Before it works on another PC, edit the paths in `.cargo/config.toml`:
- the `self-contained` folder of your rustup GNU toolchain
  (`%USERPROFILE%\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\lib\self-contained`)
- the three `libwinapi_shcore-...-scaling-...a` files in your cargo registry folder
  (`%USERPROFILE%\.cargo\registry\src\<index folder>\winapi-x86_64-pc-windows-gnu-0.4.0\lib\`)
- remove the line `target-dir = "c:/tmp/scramble-target"` so output goes to `target\` as usual.
Then `cargo build --release` and run `target\release\scramble-game.exe`.
Option B is fragile; prefer option A for a public repository.

## What belongs in source control
Commit: `Cargo.toml`, `Cargo.lock` (exact dependency versions), `src/main.rs`, `rust-toolchain.toml`, `.gitignore`,
`README.txt`, `BUILD.md`, `MECHANICS.md`, `mechanics.json` (+ the option B files only if you use option B).

Do not commit (temporary / rebuilt): `target/`, `bin-out/`, `*.exe`, `shots/`, `scramble_scores.txt` (the player's
saved high scores), and any build output folder such as `c:\tmp\scramble-target`.

## Using it
Controls: arrows/WASD move, Z or Space laser, X bomb. Test options:
`scramble-game.exe --screenshot out.png`, `scramble-game.exe --self-test out.json`.

## Normal MSVC build (alternative)
Install Visual Studio Build Tools (Desktop development with C++), delete `rust-toolchain.toml`, `.cargo/` and `libs/`,
then `cargo build --release`.
