# Sailing

The player's sailing state, and sailing their boat: taking the helm, the sail controls, heading and routed trips across the sea.

```luau
local Sailing = require("@volcren/sailing")
```

Being aboard is varbit 19104 (`sailing_player_is_on_player_boat`). Aboard, the player's position is a tile of the boat's own map (x above 14000, plane 1, placed anew each time they board), not the sea's. The dock's objects, its gangplank included, are among `Objects` with `view` 0 and tiles of the sea's map, so pick them by name or id rather than by distance from the player. Disembark is on the gangplank of the berth the boat is moored at; another berth's answers "I can't do that from here!".

Steering is varbit 19205 (`sailing_sidepanel_player_at_helm`): "Navigate" on the boat's Helm sets it to 1 and "Stop-navigating" back to 0, whether the sailing panel is shown or not. The same clicks also change varbit 19105 (`sailing_boat_facility_lockedin`, 3 at the helm, 0 free), which names the facility the player is locked into.

The boat's move mode is varbit 19175 (`sailing_sidepanel_boat_move_mode`): 0 stopped, 2 sailing, 3 reversing, and 4 after boarding or relogging until the first order. The sailing panel's Facilities section shows the controls for the mode: "Set sails", "Reverse" and "Set sails" when stopped, "Un-set sails", "Lower speed" and "Raise speed" when sailing, and "Stop boat", "Reverse" and "Stop boat" when reversing. Speed changes no varbit. Un-setting the sails drifts the boat 3 to 6 tiles before it rests.

While sailing, gusts of wind come: varbit 19110 (`sailing_boat_time_till_trim`) counts down to the next, then varbit 19111 (`sailing_boat_time_trim_window`) counts down the gust, about 8 seconds, while "Trim" on the boat's Sails gives Sailing XP and a burst of speed (varbit 19112, `sailing_boat_speedboost_duration`). The helmsman can trim without leaving the helm.

At the helm, the sea gives a "Set heading" entry whose tile is the one under the cursor. The boat turns toward it in place or under way, but not while blocked, as at a berth. A heading is 0 to 2047, snapped by the game to 16 directions: 0 faces south, 512 west, 1024 north and 1536 east. The hull reaches well ahead of the boat's position (7 tiles for a sloop, 3 behind), which is why routes keep the whole hull clear rather than the boat's tile.

## Constants

Definition:
```luau
Sailing.ABOARD_VARBIT = 19104
Sailing.AT_HELM_VARBIT = 19205
Sailing.MODE_VARBIT = 19175
Sailing.TRIM_WINDOW_VARBIT = 19111
Sailing.SPEED_BOOST_VARBIT = 19112
Sailing.SAILING = 2
Sailing.REVERSING = 3
Sailing.HELM = "Helm"
Sailing.SAILS = "Sails"
Sailing.TRIM = "Trim"
Sailing.NAVIGATE = "Navigate"
Sailing.SET_HEADING = "Set heading"
Sailing.CANCEL = "Cancel"
Sailing.SET_SAILS = "Set sails"
Sailing.UNSET_SAILS = "Un-set sails"
Sailing.STOP_BOAT = "Stop boat"
Sailing.REVERSE = "Reverse"
Sailing.RAISE_SPEED = "Raise speed"
Sailing.LOWER_SPEED = "Lower speed"
Sailing.HEADINGS = 2048
Sailing.DIRECTIONS = 16
Sailing.TILE = 128
Sailing.AIM_TILES = { 9, 7, 11, 6, 13 }
Sailing.ARRIVE = 3
Sailing.LOOKAHEAD = 6
Sailing.SHARP_TURN = 3
Sailing.SEGMENTS_AHEAD = 8
Sailing.STOP_DRIFT = 3
Sailing.STUCK_MS = 3600
Sailing.STUCK_TILES = 0.5
Sailing.LEAVE_MS = 15000
Sailing.REVERSE_MS = 2400
Sailing.SAIL_TIMEOUT_MS = 600000
Sailing.WAIT_MS = 2400
Sailing.POLL_MS = 120
Sailing.ATTEMPTS = 3
Sailing.TRIM_REACTION_MS = { 300, 1800 }
```
The varbits and move modes above, and the options of the helm, the sea and the sail controls. `AIM_TILES` are the distances ahead tried, in order, for a heading click: far enough that the boat's own deck and sails aren't under the cursor. `sail_to` steers toward the point `LOOKAHEAD` tiles further along its route, searching `SEGMENTS_AHEAD` legs for where the boat is; it stops before a turn of `SHARP_TURN` directions or more, because a boat turning under way swings its hull wide, and un-sets the sails `STOP_DRIFT` tiles early. A boat that moved under `STUCK_TILES` in `STUCK_MS` while sailing, or never finished a turn, is stuck: it reverses for `REVERSE_MS` to 1.5 times that and routes again, up to `ATTEMPTS` times. `LEAVE_MS` is how long it reverses out of a berth waiting for a route. `TRIM_REACTION_MS` is the range of the pause before trimming.

## Sailing.is_aboard

Definition:
```luau
function Sailing.is_aboard(): boolean
```
Whether the player is aboard a player's boat, their own or a friend's.

Example:
```luau
local Sailing = require("@volcren/sailing")

print("aboard:", Sailing.is_aboard())
```

## Sailing.is_navigating

Definition:
```luau
function Sailing.is_navigating(): boolean
```
Whether the player is at the boat's helm, steering it, rather than just aboard.

Example:
```luau
local Sailing = require("@volcren/sailing")

if Sailing.is_aboard() and not Sailing.is_navigating() then
	print("aboard, away from the helm")
end
```

## Sailing.mode

Definition:
```luau
function Sailing.mode(): number?
```
The boat's move mode (varbit 19175), `nil` if unreadable.

Example:
```luau
local Sailing = require("@volcren/sailing")

print(Sailing.mode() == Sailing.SAILING)
```

## Sailing.is_under_way

Definition:
```luau
function Sailing.is_under_way(): boolean
```
Whether the boat is sailing or reversing.

Example:
```luau
local Sailing = require("@volcren/sailing")

if Sailing.is_under_way() then
	Sailing.stop()
end
```

## Sailing.boat

Definition:
```luau
function Sailing.boat(): Boat?
```
The boat the player is aboard (`Host.boat`), `nil` when not aboard.

Example:
```luau
local Sailing = require("@volcren/sailing")

local boat = Sailing.boat()
if boat then
	print(boat.x, boat.y, boat.heading)
end
```

## Sailing.position

Definition:
```luau
function Sailing.position(boat: Boat): (number, number)
```
The boat's position in world tiles, with the fraction of a tile it's across.

Example:
```luau
local Sailing = require("@volcren/sailing")

local boat = Sailing.boat()
if boat then
	print(Sailing.position(boat))
end
```

## Sailing.heading_to

Definition:
```luau
function Sailing.heading_to(dx: number, dy: number): number
```
The heading (0 to 2047) that faces a step of `dx`, `dy` tiles.

Example:
```luau
local Sailing = require("@volcren/sailing")

print(Sailing.heading_to(0, 1))
```

## Sailing.direction

Definition:
```luau
function Sailing.direction(heading: number): number
```
The nearest of the 16 directions (0 to 15) to a heading; direction `d` is heading `d * 128`.

Example:
```luau
local Sailing = require("@volcren/sailing")

local boat = Sailing.boat()
if boat then
	print(Sailing.direction(boat.heading))
end
```

## Sailing.direction_to

Definition:
```luau
function Sailing.direction_to(boat: Boat, to: Tile): number
```
The direction from the boat to the centre of a tile.

Example:
```luau
local Sailing = require("@volcren/sailing")

local boat = Sailing.boat()
if boat then
	print(Sailing.direction_to(boat, { x = 1850, y = 2905 }))
end
```

## Sailing.navigate

Definition:
```luau
function Sailing.navigate(): boolean
```
Takes the helm with "Navigate" unless already navigating, and waits until the player is at it. False when not aboard or the helm can't be clicked.

Example:
```luau
local Sailing = require("@volcren/sailing")

print(Sailing.navigate())
```

## Sailing.can

Definition:
```luau
function Sailing.can(option: string): boolean
```
Whether the sail controls show a button with that option now. It doesn't open the panel, so it's false while another section is shown.

Example:
```luau
local Sailing = require("@volcren/sailing")

print(Sailing.can(Sailing.STOP_BOAT))
```

## Sailing.control

Definition:
```luau
function Sailing.control(option: string): boolean
```
Takes the helm, opens the sailing panel's Facilities section and presses the control with that option, then waits until the move mode changes. Speed changes return once pressed, as no varbit shows them.

Example:
```luau
local Sailing = require("@volcren/sailing")

if Sailing.control(Sailing.SET_SAILS) then
	Sailing.control(Sailing.RAISE_SPEED)
end
```

## Sailing.stop

Definition:
```luau
function Sailing.stop(): boolean
```
Un-sets the sails, or stops a reversing boat, and waits until it has stopped drifting.

Example:
```luau
local Sailing = require("@volcren/sailing")

print(Sailing.stop())
```

## Sailing.set_heading

Definition:
```luau
function Sailing.set_heading(direction: number): boolean
```
Takes the helm and sets the heading to one of the 16 directions by clicking the sea that way. It doesn't wait for the turn. When something else shares the spot (a bird, a ship), it picks "Set heading" from the menu.

Example:
```luau
local Sailing = require("@volcren/sailing")

Sailing.set_heading(8)
```

## Sailing.can_trim

Definition:
```luau
function Sailing.can_trim(): boolean
```
Whether a gust is blowing, so the sails can be trimmed now.

Example:
```luau
local Sailing = require("@volcren/sailing")

print(Sailing.can_trim())
```

## Sailing.trim

Definition:
```luau
function Sailing.trim(): boolean
```
Trims the sails during a gust, after a short pause, and waits until the gust is used. False when no gust is blowing.

Example:
```luau
local Sailing = require("@volcren/sailing")

if Sailing.can_trim() then
	Sailing.trim()
end
```

## Sailing.route

Definition:
```luau
function Sailing.route(to: Tile): ({ Tile }?, string?)
```
A sea route for the player's boat to `to` (`Host.sea_route` with its hull): the tiles where it changes course, without its own tile. A `to` on land or too close to it ends at the nearest water the boat fits.

Example:
```luau
local Sailing = require("@volcren/sailing")

local legs, why = Sailing.route({ x = 1995, y = 2790 })
print(legs and #legs, why)
```

## Sailing.sail_to

Definition:
```luau
function Sailing.sail_to(to: Tile, options: SailOptions?): boolean
```
Sails the player's boat to within `arrive` tiles of `to` (default `ARRIVE`) and stops it there, routing around land. From a berth with no route, it reverses out first. It trims the sails at every gust on the way. Gives up after `timeout_ms` (default `SAIL_TIMEOUT_MS`), leaving the boat stopped. It doesn't dock.

Example:
```luau
local Sailing = require("@volcren/sailing")

if not Sailing.sail_to({ x = 1995, y = 2790 }) then
	print("didn't get there")
end
```
