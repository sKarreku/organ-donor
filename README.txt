ORGAN DONOR 1.0.0
An engine swap mod for story mode, by sKarreku
https://github.com/sKarreku/organ-donor
https://www.youtube.com/@sKarreku

Take the engine out of one car and put it in another.


WHAT YOU NEED
  - your own copy of the game, Xbox Series version 1.0.2.1
  - a port to play it with: tested with larp-more-better 0.8.1 only.
    You can install it with any other (larp, Tequila, Vodka, VIctory,
    darner ...), but those aren't tested yet, so it may not work
  - ViceHook (tested with 0.13.0)
  - 1.6 GB of free space


INSTALL
  1. Back up your saves.
  2. Extract the whole zip, anywhere you like.
  3. Close the game, start OrganDonor-Setup.exe, choose the
     folder of the port you play with and your game, and press Install. It
     copies the mod and builds its engine models and badges from your copy
     of the game. That takes a minute or two.
     Your game's files are only read, never changed.
     Windows may warn about an unknown program: "More info", then
     "Run anyway".
  4. If something is left to do, the setup says what, with a button
     for it: getting ViceHook, and one line in lmb.toml, under
     [overrides] (larp-more-better only):
     LARP_PLUGIN_HOST = "ViceHook.dll"
  5. Start the game and load your story save.
     "Abandoned Garage" is now on the map, in Port Gellhorn.


IN THE GARAGE
  Pick the lock, drive in, stop, then hold E (d-pad right).

  Move       arrow keys    d-pad
  Fit, open  Enter         A / Cross
  Back       Esc           B / Circle
  Look       mouse         right stick
  Zoom       wheel         triggers
  Rev it     hold R        hold RT / R2   (Sound & flames page)


PAID CARS
  If your game has the Elegy, the Dominator Buggy or Wyman's kit car,
  you can build on them like on any other car. The mod doesn't unlock
  them.


SETTINGS
  mods\organdonor\organdonor.txt


UNINSTALL
  Delete mods\OrganDonor.asi, mods\organdonor and
  mods\loose\dl-engines. Swapped cars go back to their own engines.
  Cars you registered stay yours.


PROBLEMS
  Start the setup again: it repairs what is missing or damaged.
  Look for "ORGAN DONOR" in mods\ViceHook.log, and open an issue on
  GitHub with those lines and the port you play with.
  If the game freezes in the garage, wait ten seconds before you
  close it, and attach mods\organdonor\stall.txt to the issue.


Unofficial fan project, not affiliated with or endorsed by the makers
of the game. All trademarks belong to their owners.
