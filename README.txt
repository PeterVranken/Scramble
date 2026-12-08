SCRAMBLE - current state

Source code: this folder (src\main.rs). Notes on numbers: MECHANICS.md and mechanics.json.
Built program: c:\tmp\scramble-target\debug\scramble-game.exe (the build cannot write into this folder in this setup).
Run it normally to play. Controls: arrows/WASD move, Z/Space laser, X bomb. High scores are saved in scramble_scores.txt next to where the game is started.
Options: --screenshot <file.png>, --self-test <file.json>.
To build yourself: install Rust, then run "cargo build" here (settings in .cargo\config.toml are specific to this PC).
