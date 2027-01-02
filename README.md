![ORGAN DONOR](docs/banner.jpg)

# ORGAN DONOR

**Take the engine out of one car and put it in another.**

An engine swap mod for story mode. The engine you pick is the one you see under the hood, the one you hear and the one you drive.

170 cars. 167 engines. Turbo, supercharger or both. That's 107,404 builds, before you even pick a colour.

A mod by **sKarreku** · [YouTube](https://www.youtube.com/@sKarreku)

## What you can do

- Find the abandoned garage in Port Gellhorn (it's on your map), pick the lock and drive in
- Swap engines and gearboxes between cars
- Add a turbo, two turbos, a supercharger, or both kinds, and choose where the turbo sits: beside the engine, behind a headlight or over the radiator
- Paint the engine part by part
- Switch between RWD, FWD and AWD
- Tune the engine, upgrade the brakes and suspension, drop some weight, add steering angle for drifting
- Set the ride height, track width and camber
- Give every car its own sound and exhaust flames
- Take off the hood, bumpers, doors or headlights
- Fit the parts the game's own mod shops have for your car, all from one menu
- Take a car apart and keep the parts for your next build
- Register the car for free, and it shows up in Scooter Bros like any other car you own

Your builds are still there after you save and quit.

## What you need

| | Tested with |
|---|---|
| Your own copy of the game | Xbox Series version **1.0.2.1** |
| A port to play it with | [larp-more-better](https://github.com/larp-more-better/larp-more-better) **0.8.1**, [others](#which-ports) not yet |
| [ViceHook](https://github.com/0x000NULL/vicehook) | **0.13.0** |

Other versions may work, but they haven't been tested. The mod checks the game's version when it starts and leaves out what doesn't match.

## Which ports

| Port | |
|---|---|
| larp-more-better 0.8.1 | Tested, works |
| Other versions of larp-more-better | Not tested yet |
| larp, Tequila, Vodka, Nerr, SHADDER, bandaid, MiniXS | Not tested yet |
| darner (native build, January 2027) | Works, [says a player](../../issues/4). In the menu, pick with the keyboard: A and B on the controller don't do anything there yet |
| VIctory, foxhound, Ocean Drive, Coroq | Not tested yet |
| Any other port that runs the same version of the game and has ViceHook | Not tested yet |

You can install it with any of them. The setup knows where the ones above keep their mods, and says when yours isn't tested. It may work, it may not: back up your saves first, and please [tell us](../../issues) how it went, so it can go on the list.

## Install

1. **Back up your saves.** Cars you register and parts you fit are written into your save by the game, like any other car.
2. Download `OrganDonor-1.0.1.zip` from [Releases](../../releases/latest) and extract all of it, anywhere you like.
3. Close the game, start **`OrganDonor-Setup.exe`**, choose the folder of the port you play with and your game, and press **Install**. It copies the mod and builds its engines and badges. That takes a minute or two and needs 1.6 GB of free space.

   ![The setup](docs/setup.png)
4. If something is left to do, the setup says what, with a button for it: getting ViceHook, and with larp-more-better one line in `lmb.toml`, under `[overrides]`:
   ```toml
   LARP_PLUGIN_HOST = "ViceHook.dll"
   ```
5. Start the game and load your story save. **Abandoned Garage** is now on the map.

It should look like this:

```
mods\
  ViceHook.dll            (from ViceHook)
  vicerpf_mods.dll
  OrganDonor.asi
  organdonor\
  loose\dl-engines\       (built by the setup)
```

None of the game's own files is changed. The setup isn't signed, so Windows may warn you about an unknown program: "More info", then "Run anyway". Its source is in [`setup`](setup), if you'd rather build it yourself.

Start the setup again at any time: it repairs what is missing or damaged, and leaves your settings alone.

## Update

- **From 1.0.0:** download the new zip from [Releases](../../releases/latest), extract it, close the game, start the **new** `OrganDonor-Setup.exe` and press **Update**.
- **From 1.0.1 on:** close the game and start the setup you have. When there is a newer version, it offers it: one button gets it, checks it and installs it.

Your parts, cars and settings stay. When it opens, the setup asks GitHub for the newest version. It sends nothing about you or your PC.

## In the garage

Drive in, stop, then hold **E** (d-pad right on a controller).

| | Keyboard | Controller |
|---|---|---|
| Move through the menu | arrow keys | d-pad |
| Fit, open | Enter | A / ✕ |
| Back, leave | Esc | B / ○ |
| Look around | mouse | right stick |
| Zoom | wheel | triggers |
| Rev it (Sound & flames page) | hold R | hold RT / R2 |

Engines, gearboxes, drivetrains, turbos and tuning cost money, paid from your BuckMe account. Your balance is at the top of the menu. Parts you already own, paint, body parts and registering the car are free. To make everything free, set `upgrade_prices` and `engine_prices` to 0 in the settings.

### The Elegy, the Dominator Buggy and Wyman's kit car

If your game has these paid cars, you can build on them like on any other car: engine swaps, turbos, drivetrain, parts and paint. The mod doesn't unlock them, and their own engines aren't in the list for other cars.

## What the setup does

The engines you see under the hood are 2,469 models, 1.6 GB. They're made from the game's own cars, so they aren't in this repo or in the download. The setup builds them on your PC from **your** copy of the game:

- it reads the cars it needs out of your game's archives (reading only)
- `organdonor.recipe` tells it which parts of which car to take and where they go, and adds what is ours: the turbos, superchargers and pipes
- it checks every finished model, so a wrong or damaged one never gets into your game
- it makes the 93 pictures of car makers' badges and logos you see at the garage, out of your game's own pictures

The recipe is made for game version 1.0.2.1. With any other version the setup stops and says so.

## Settings

Everything is in `mods\organdonor\organdonor.txt`, with a line of explanation each: prices, the calm zone around the garage, and a switch for each feature. The game reads it when it starts.

## If something doesn't work

- **No garage on the map:** open `mods\ViceHook.log` and look for `ORGAN DONOR`. If it isn't there, the plugin wasn't loaded: check step 4.
- **The engine under the hood doesn't change, or you get a plain panel:** start the setup again, it says what is missing. `mods\vicerpf_mods.log` says how many files the game found.
- **Anything else:** open an issue with the port you play with and its version, what you did, and the lines from `ViceHook.log`.

## Known issues

- In a crash a swapped engine moves back with the front of the car, but it doesn't crumple.
- Placing a turbo by hand and liveries from other cars are marked "Coming soon" in the menu.

## Uninstall

Delete `mods\OrganDonor.asi`, `mods\organdonor` and `mods\loose\dl-engines`. If no other mod uses it, delete `mods\vicerpf_mods.dll` too. Your swapped cars go back to their own engines. Cars you registered stay yours.

## Credits

Built on other people's work: ViceHook, Kerosene, the vicerpf mod loader, ViceNet and VISE. The full list and their licences are in [CREDITS.md](CREDITS.md).

---

Unofficial fan project, not affiliated with or endorsed by the makers of the game. All trademarks belong to their owners. You need your own copy of the game.
