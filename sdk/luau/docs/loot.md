# Loot

Tells the loader's loot tracker, through [Host.loot_banked](host.md), about items that reach or leave the bank while it isn't open. The tracker counts what the account holds, and it only sees the bank while the bank is open, so loot banked straight from a reward chest or window (such as the Lunar Chest's "Bank-all") is missed unless the script reports it. The items count at once and are matched against the bank when it is next open, whether or not it was seen earlier in the run, so they never count twice.

```luau
local Loot = require("@volcren/loot")
```

## Loot.add

Definition:
```luau
function Loot.add(id: number, quantity: number?)
```
Counts `quantity` (default 1) of item `id` as gone into the bank, so earned. Report only items that went to the bank: anything else is cancelled out when the bank is next open. Outside the loader the call does nothing.

Example:
```luau
local LunarChest = require("@volcren/lunar_chest")
local Loot = require("@volcren/loot")

local held = LunarChest.items() or {}
if LunarChest.bank_all() then
	for _, slot in ipairs(held) do
		Loot.add(slot.id, slot.quantity)
	end
end
```

## Loot.remove

Definition:
```luau
function Loot.remove(id: number, quantity: number?)
```
Counts `quantity` (default 1) of item `id` as taken out of the bank where the tracker can't see it, so spent.

Example:
```luau
local Loot = require("@volcren/loot")

Loot.remove(995, 5000)
```
