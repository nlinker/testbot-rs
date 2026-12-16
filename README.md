# testbot-rs

StarCraft: Brood War bot on [bwapi-rs](../bwapi-rs). Zerg logic is inspired by Chris Coxe's
[ZZZKBot](https://github.com/chriscoxe/ZZZKBot); the implementation is original.

Bot logic is in src/; src/main.rs builds the deploy launcher. Maps are bundled in maps/sscai/.
The bw_stuff/ tree holds the runtime configuration, BWAPI, the bot DLL, and match logs outside the game install.

The project targets i686-pc-windows-msvc for the 32-bit game process, configured in .cargo/config.toml.
It uses the sibling ../bwapi-rs checkout as a path dependency.

## Build and run

Install Rust 1.88 and the i686-pc-windows-msvc target. Then run cargo build followed by cargo run.

cargo run copies the built bot DLL into bw_stuff/bwapi-data/ai, uses the checked-in BWAPI.dll v4.4.0 and bwheadless.exe from bw_stuff, syncs bundled maps to bw_stuff/maps and to the game's maps directory, then launches
StarCraft through bwheadless. The game path defaults to ../scbw; override it with cargo run -- --scbw <path>
or the SCBW_DIR environment variable.

The install tree is only written for map files required by StarCraft. The selected map and opponents are configured
in bw_stuff/bwapi-data/bwapi.ini. Logs are written under bw_stuff/bwapi-data/.
