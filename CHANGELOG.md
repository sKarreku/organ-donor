# Changelog

## 1.0.1

**Fixed**

- The game could freeze, then crash, when you held E or the pad's button to go into the garage, and when an engine went into a car. The engine and garage models had a mistake in their collision. Whether it showed was decided anew each time the game started, so it could work all evening and freeze the next day. Run the setup again: it builds the corrected models.
- A car could vanish, also from your phone and garage, when you had taken it apart in another save or in an earlier one. The mod no longer remembers taken apart cars once a save is loaded. You don't have to edit `garage_state.txt`: the old lines in it are ignored.
- An engine you built into a car stays in it in your other saves when you take that car apart in one of them.
- The maker's logo was missing for 22 makers, in the window where you hold the button to enter the garage and at the top of the menu. The setup makes them now.
- When you ordered another car and your parking was full, the old one could stay standing for a minute. It goes after a few seconds now, and waits for you in Scooter Bros.
- Some engines gave a car their sound and look, but not their real power, when the game had that engine's own car come already tuned.

**New**

- The setup sees which version you have, looks on GitHub for a newer one, and updates itself and the mod with one button. It also remembers your folders. (The setup of 1.0.0 can't do this yet: get 1.0.1 by hand once.)

**Changed**

- The garage uses the game's own upgrades: engine stages 1 to 4, gearbox levels, turbo and supercharger, with the prices and the gains the mod shops have for each car. It shows what a mod shop already fitted, and a mod shop sees what the garage fitted. Cars you tuned here before get the matching parts for free.
- Full kits bring their engine stage, gearbox level and turbo or supercharger with them.

If you had turned the studio off with `studio|0` in `organdonor.txt`, you can turn it on again: put the `#` back in front of it.

## 1.0.0

First release.

- Engine and gearbox swaps between cars: 170 cars, 167 engines, seen, heard and driven
- Turbo, twin turbo, supercharger or twincharged, with a choice of where the turbo sits
- RWD, FWD and AWD conversions
- Engine tune, brakes, suspension, weight and steering angle
- Ride height, track width and camber
- Engine colours, part by part
- Sound and exhaust flames for each car
- Taking parts off the car, and taking whole cars apart for their parts
- The parts of the game's own mod shops, in the same menu
- A 0-100 km/h launch test
- Free registration, so your cars show up in Scooter Bros
- A trunk with loadout and storage for the ambulance
- Prices for engines, gearboxes, drivetrains, turbos and tuning, paid from your BuckMe account (can be turned off)
- A setup that builds the engines and badges out of your own copy of the game
