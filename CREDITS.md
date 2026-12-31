# Credits

ORGAN DONOR is made by sKarreku. It stands on the work of others. Their licence texts are in [`licenses`](licenses).

| Project | Licence | What it's used for |
|---|---|---|
| [ViceHook](https://github.com/0x000NULL/vicehook), Ethan Aldrich and the ViceHook contributors | MIT | The plugin host and its SDK, and the read-only access to the game's script machine |
| ScriptHook VI's native database | CC BY 4.0 | The names of the game's functions in the SDK |
| [Kerosene](https://github.com/ACDevkit/Kerosene), ACDevkit and the Kerosene contributors | MIT | Reading the BuckMe balance, controller reading, model keys, unlocking cars, the part lists of each model |
| [VISE](https://github.com/letilav0/VISE), letilav0 | MIT | Paying from BuckMe with the game's own transaction, paint functions, and notes on performance and sound |
| [ViceNet](https://github.com/trevaun23/ViceNET), the ViceNet contributors | MIT | Names for map markers |
| [vicerpf mod loader](https://github.com/0x000NULL/vicerpf-modloader), Ethan Aldrich | MIT | Hands the engine models to the game. `mods/vicerpf_mods.dll` is version 0.2.6 with the changes in [`licenses/vicerpf-modloader-changes.patch`](licenses/vicerpf-modloader-changes.patch) |
| [vicerpf](https://github.com/0x000NULL/vicerpf), Ethan Aldrich | MIT | `setup/vicerpf-core`, version 0.9.6: reads the game's archives for the setup |
| [bcpack-rs](https://github.com/Ahmet-Dedeler/bcpack-rs), Ahmet Dedeler | MIT or Apache-2.0 | `setup/bcpack`: reads the game's pictures for the setup. Its own credits are in that folder |
| egui, Zstandard and the other Rust crates in the setup | see [`licenses/setup-crates.txt`](licenses/setup-crates.txt) | The window, packing the recipe, checking the files |
| MinHook, Tsuda Kageyu | BSD 2-Clause | Part of the vicerpf mod loader |
| [OpenRage](https://github.com/ragetools/openrage) | see its repository | Reading the game's scripts while the mod was made |

The lists in `mods/organdonor` hold names, numbers and places worked out from version 1.0.2.1 of the game. None of the game's own files is in this repository. `organdonor.recipe` says which corners of the game's models go where; the models themselves come from the player's own game.

Unofficial fan project, not affiliated with or endorsed by the makers of the game. All trademarks belong to their owners.
