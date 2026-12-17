# Wilderness

Whether the player is in the Wilderness, how deep, and who there can attack them.

```luau
local Wilderness = require("@volcren/wilderness")
```

## Constants

Definition:
```luau
Wilderness.INSIDE_VARBIT = 5963
Wilderness.GROUP = 90
Wilderness.LEVEL = 50
```
The varbit that is 1 in the Wilderness and 0 in the Ferox Enclave, and the on-screen level label.

## Wilderness.inside

Definition:
```luau
function Wilderness.inside(): boolean
```
Whether the player is in the Wilderness; false in the Ferox Enclave.

Example:
```luau
local Wilderness = require("@volcren/wilderness")

print(Wilderness.inside())
```

## Wilderness.level

Definition:
```luau
function Wilderness.level(): number
```
The Wilderness level the game shows, 0 outside. Read from the label, since the level worked out from the player's tile trails it by a step while moving. The label shows no number for a moment after entering; the tile's level (`Transports.wilderness_level`) stands in until it does.

Example:
```luau
local Wilderness = require("@volcren/wilderness")

print(Wilderness.level())
```

## Wilderness.attackers

Definition:
```luau
function Wilderness.attackers(): { PlayerInfo }
```
The loaded players who could attack you here: those whose combat level is within the Wilderness level of yours. Players inside the Ferox Enclave don't count; one whose level can't be read does. Empty outside the Wilderness.

Example:
```luau
local Wilderness = require("@volcren/wilderness")

for _, p in ipairs(Wilderness.attackers()) do
	print(p.name, p.combat_level)
end
```
