# SailingSidepanel

The sailing panel (group 937, `sailing_sidepanel` in the cache), shown in the combat tab in place of the combat options: the boat's name and hull health, and the Facilities, Stats and Crewmates sections.

```luau
local SailingSidepanel = require("@volcren/sailing_sidepanel")
```

The combat tab shows either the sailing panel or the combat options (group 593), and each has a "View" button in its top left corner that switches to the other: "Combat Options" on the panel, "Sailing Options" on the combat options. The tab's button is named after the view it shows. Varbit 19151 (`sailing_sidepanel_visible`) says whether the panel is the one shown, and varbit 19153 (`sailing_sidepanel_visible_from_combat_tab`) whether the panel can be shown at all; it stays 1 off a boat, where the panel says "Not on boat" with empty stats. The game shows the panel by itself on boarding and the combat options on disembarking. [Combat](combat.md)'s `open` switches back to the combat options, so combat code works aboard.

The open section is varbit 19152 (`sailing_sidepanel_tabs`): 0 Facilities, 1 Stats, 2 Crewmates. It's kept while the combat options show, and across boarding. The hull health is varbits 19181 and 19177 (`sailing_sidepanel_boat_hp` and `_hp_max`), which keep the last boat's health after disembarking, so `hp` reads them only aboard.

## Constants

Definition:
```luau
SailingSidepanel.GROUP = 937
SailingSidepanel.HEADER = 1
SailingSidepanel.COMBAT_INDEX = 11
SailingSidepanel.NAME = 2
SailingSidepanel.CONTROLS = 25
SailingSidepanel.COMBAT_GROUP = 593
SailingSidepanel.SAILING_CHILD = 48
SailingSidepanel.VIEW_OPTION = "View"
SailingSidepanel.SECTION_BUTTONS = { facilities = 33, stats = 34, crewmates = 35 }
SailingSidepanel.SECTION_OPTIONS = { facilities = "Facilities", stats = "Stats", crewmates = "Crewmates" }
SailingSidepanel.SECTIONS = { [0] = "facilities", [1] = "stats", [2] = "crewmates" }
SailingSidepanel.AVAILABLE_VARBIT = 19153
SailingSidepanel.SHOWN_VARBIT = 19151
SailingSidepanel.SECTION_VARBIT = 19152
SailingSidepanel.HP_VARBIT = 19181
SailingSidepanel.HP_MAX_VARBIT = 19177
SailingSidepanel.SWITCH_TIMEOUT_MS = 2400
SailingSidepanel.POLL_MS = 100
```
The interface piece numbers: the panel's header with its "View Combat Options" button at `COMBAT_INDEX`, the boat's name, the Facilities section's sail controls (used by [Sailing](sailing.md)), and the combat options' "View Sailing Options" button. Then the section buttons and their options, the section varbit's values, the varbits described above, and the waits for a switch and between looks.

## SailingSidepanel.is_available

Definition:
```luau
function SailingSidepanel.is_available(): boolean
```
Whether the combat tab can show the sailing panel.

Example:
```luau
local SailingSidepanel = require("@volcren/sailing_sidepanel")

print(SailingSidepanel.is_available())
```

## SailingSidepanel.is_shown

Definition:
```luau
function SailingSidepanel.is_shown(): boolean
```
Whether the combat tab shows the sailing panel rather than the combat options, whichever tab is open.

Example:
```luau
local SailingSidepanel = require("@volcren/sailing_sidepanel")

print(SailingSidepanel.is_shown())
```

## SailingSidepanel.is_open

Definition:
```luau
function SailingSidepanel.is_open(): boolean
```
Whether the combat tab is open and shows the sailing panel.

Example:
```luau
local SailingSidepanel = require("@volcren/sailing_sidepanel")

print(SailingSidepanel.is_open())
```

## SailingSidepanel.section

Definition:
```luau
export type Section = "facilities" | "stats" | "crewmates"

function SailingSidepanel.section(): Section?
```
The panel's section, also while the combat options show. Nil when the panel isn't available.

Example:
```luau
local SailingSidepanel = require("@volcren/sailing_sidepanel")

print(SailingSidepanel.section())
```

## SailingSidepanel.hp

Definition:
```luau
function SailingSidepanel.hp(): (number?, number?)
```
The boat's hull health and its most, whether the panel is open or not. Nil off a boat.

Example:
```luau
local SailingSidepanel = require("@volcren/sailing_sidepanel")

local hp, max = SailingSidepanel.hp()
print(hp, max)
```

## SailingSidepanel.boat_name

Definition:
```luau
function SailingSidepanel.boat_name(): string?
```
The name of the boat the player is aboard, from the panel. Nil off a boat or when the panel isn't open.

Example:
```luau
local SailingSidepanel = require("@volcren/sailing_sidepanel")

if SailingSidepanel.open() then
	print(SailingSidepanel.boat_name())
end
```

## SailingSidepanel.open

Definition:
```luau
function SailingSidepanel.open(): boolean
```
Opens the combat tab via `SidePanels.open` and, when it shows the combat options, clicks "View Sailing Options". `true` once the panel shows; `false` when it isn't available or didn't show.

Example:
```luau
local SailingSidepanel = require("@volcren/sailing_sidepanel")

print(SailingSidepanel.open())
```

## SailingSidepanel.open_combat

Definition:
```luau
function SailingSidepanel.open_combat(): boolean
```
Opens the combat tab via `SidePanels.open` and, when it shows the sailing panel, clicks "View Combat Options". `true` once the combat options show. `Combat.open` does the same.

Example:
```luau
local SailingSidepanel = require("@volcren/sailing_sidepanel")

print(SailingSidepanel.open_combat())
```

## SailingSidepanel.open_section

Definition:
```luau
function SailingSidepanel.open_section(section: Section): boolean
```
Opens the panel and clicks `section`'s button unless it's already open. `true` once `section` shows.

Example:
```luau
local SailingSidepanel = require("@volcren/sailing_sidepanel")

print(SailingSidepanel.open_section("stats"))
```
