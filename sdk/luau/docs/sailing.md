# Sailing

The player's sailing state: whether they're aboard a boat and whether they're steering it.

```luau
local Sailing = require("@volcren/sailing")
```

Being aboard is varbit 19104 (`sailing_player_is_on_player_boat`). Aboard, the player's position is a tile of the boat's own map (around 14400, 14400 on plane 1), not the sea's, and the dock's gangplank isn't among `Objects`.

Steering is varbit 19205 (`sailing_sidepanel_player_at_helm`): "Navigate" on the boat's Helm sets it to 1 and "Stop-navigating" back to 0, whether the sailing panel is shown or not. The same clicks also change varbit 19105 (`sailing_boat_facility_lockedin`, 3 at the helm, 0 free), which names the facility the player is locked into.

## Constants

Definition:
```luau
Sailing.ABOARD_VARBIT = 19104
Sailing.AT_HELM_VARBIT = 19205
```
The varbits for being aboard and being at the helm.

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
