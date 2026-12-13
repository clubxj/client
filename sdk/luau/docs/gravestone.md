# Gravestone

The player's own grave after a death: whether there is one, where it is, and its interface (group 672, "Check" on the grave).

```luau
local Gravestone = require("@volcren/gravestone")
```

Rules the game enforces:
- **Timer.** A grave lasts 15 minutes. The timer stops while logged out, idle for over 10 seconds or with the grave's interface open. After that the items are at Death's Office, for a higher fee.
- **Fee.** Items worth 100,000 coins or more sit in the paid section until its fee is paid, from Death's Coffer or else the bank.
- **Discarding.** The interface can discard items for good to lower the fee. Nothing here does that.
- **Another death** adds to the same grave, at its old place.
- **Instances.** The grave appears outside the instance, not always where expected.
- **Food and potions** aren't kept in it.

[ItemRetrieval](itemretrieval.md) is the separate interface of bosses whose keeper holds the items.

**Not run live yet:** `unlock` and taking from the paid section. They follow the client's own interface scripts.

## Constants

Definition:
```luau
Gravestone.GROUP = 672
Gravestone.CONTAINER = 525
Gravestone.CLOSE = 3
Gravestone.GRID = { free = 6, paid = 13 }
Gravestone.BUTTON = { free = 8, paid = 15 }
Gravestone.INDEX_VARBIT = 10464
Gravestone.DURATION_VARBIT = 10465
Gravestone.DEATH_VARP = 3916
Gravestone.FEE_VARC = 399
Gravestone.COFFER_VARC = 400
Gravestone.TILE_VARC = 401
Gravestone.NPC_BASES = { 9857, 10112 }
Gravestone.MAP_GROUP = 595
Gravestone.MAP_CLOSE = { child = 37, index = 1 }
Gravestone.MAP_ORB = { group = 160, child = 49, option = "Floating World Map" }
Gravestone.LOOT_OPTION = "Loot"
Gravestone.CHECK_OPTION = "Check"
Gravestone.TAKE_ALL_OPTION = "Take-All"
Gravestone.TAKE_OPTION = "Take"
Gravestone.UNLOCK_OPTION = "Unlock"
Gravestone.FULL = "not everything fits in the inventory"
Gravestone.UNPAID = "the fee wasn't paid"
Gravestone.OPEN_TIMEOUT_MS = 5000
Gravestone.LOOT_TIMEOUT_MS = 3000
Gravestone.TAKE_TIMEOUT_MS = 3000
Gravestone.UNLOCK_TIMEOUT_MS = 4000
Gravestone.MAP_TIMEOUT_MS = 4000
Gravestone.POLL_MS = 50
```
Interface group, item container and components; the varbits, varp and varcs holding the grave's state; the base NPC ids the grave's index is added to (plain and angel graves); the world map's parts `locate` uses; menu options; the reasons `loot` returns; and wait lengths.

## Gravestone.exists

Definition:
```luau
function Gravestone.exists(): boolean
```
Whether the account has a grave anywhere in the world. Known right after respawning; a death that leaves nothing behind makes none.

Example:
```luau
print(Gravestone.exists())
```

## Gravestone.ticks_left

Definition:
```luau
function Gravestone.ticks_left(): number
```
Game ticks until the grave goes to Death's Office, 0 without a grave. A new grave has 1500.

Example:
```luau
print(Gravestone.ticks_left() * 0.6, "seconds left")
```

## Gravestone.death_tile

Definition:
```luau
function Gravestone.death_tile(): NavTile?
```
Where the last death was, as a real-world tile even when it was in an instance. It stays set after the grave is gone and isn't always where the grave is: use `locate` for that.

Example:
```luau
local tile = Gravestone.death_tile()
print(tile and tile.x, tile and tile.y)
```

## Gravestone.locate

Definition:
```luau
function Gravestone.locate(): NavTile?
```
The grave's tile, from anywhere: opens the world map, the only place the client learns it, and closes it again. Nil without a grave or when the map didn't show it.

Example:
```luau
local Walker = require("@volcren/walker")

local tile = Gravestone.locate()
if tile then
	Walker.walk(tile)
end
```

## Gravestone.npc

Definition:
```luau
function Gravestone.npc(): Npc?
```
Your own grave when it is loaded, never another player's.

Example:
```luau
local npc = Gravestone.npc()
print(npc and npc.x, npc and npc.y)
```

## Gravestone.is_open

Definition:
```luau
function Gravestone.is_open(): boolean
```
Whether the interface is open.

Example:
```luau
print(Gravestone.is_open())
```

## Gravestone.wait_open

Definition:
```luau
function Gravestone.wait_open(timeout_ms: number?): boolean
```
Waits up to `timeout_ms` (default `OPEN_TIMEOUT_MS`) for the interface to be open with its fee loaded.

Example:
```luau
print(Gravestone.wait_open())
```

## Gravestone.open

Definition:
```luau
function Gravestone.open(): boolean
```
Opens the interface with "Check" on the grave, which takes nothing. False when the grave isn't loaded.

Example:
```luau
if Gravestone.open() then
	print(#(Gravestone.items() or {}), "stacks")
end
```

## Gravestone.fee

Definition:
```luau
function Gravestone.fee(): number?
```
Coins to pay before the paid section can be taken, 0 once paid or when nothing costs anything. Nil while the interface isn't open.

Example:
```luau
print(Gravestone.fee())
```

## Gravestone.coffer

Definition:
```luau
function Gravestone.coffer(): number?
```
Coins in Death's Coffer, which pays the fee before the bank does. Nil while the interface isn't open.

Example:
```luau
print(Gravestone.coffer())
```

## Gravestone.items

Definition:
```luau
function Gravestone.items(): { ItemSlot }?
```
Every stack in the grave (`slot`, `id`, `quantity`), both sections together. Nil when the interface isn't open.

Example:
```luau
for _, item in ipairs(Gravestone.items() or {}) do
	print(item.id, item.quantity)
end
```

## Gravestone.cells

Definition:
```luau
function Gravestone.cells(section: Section): { Widget }
```
The shown item cells of the "free" or "paid" section; `item_id` tells what each holds.

Example:
```luau
for _, cell in ipairs(Gravestone.cells("paid")) do
	print(cell.item_id)
end
```

## Gravestone.unlock

Definition:
```luau
function Gravestone.unlock(max_fee: number): boolean
```
Pays the fee when it is at most `max_fee` coins. True when there is nothing left to pay. **Spends coins.**

Example:
```luau
if Gravestone.open() then
	Gravestone.unlock(10000)
end
```

## Gravestone.take_all

Definition:
```luau
function Gravestone.take_all(section: Section): boolean
```
Clicks a section's Take-All button. True once something was taken, or when the section is empty. False for the paid section while its fee is unpaid.

Example:
```luau
if Gravestone.open() then
	Gravestone.take_all("free")
end
```

## Gravestone.take

Definition:
```luau
function Gravestone.take(item: Item.Item | { Item.Item }): boolean
```
Takes the first stack of `item` (ids or names) from either section. False when there is none, its fee is unpaid or it didn't fit.

Example:
```luau
if Gravestone.open() then
	Gravestone.take("Granite dust")
end
```

## Gravestone.close_button

Definition:
```luau
function Gravestone.close_button(): Widget?
```
The close button, nil when the interface isn't open.

Example:
```luau
print(Gravestone.close_button() ~= nil)
```

## Gravestone.close

Definition:
```luau
function Gravestone.close(key_probability: number?): boolean
```
Closes the interface, leaving the rest in the grave; see [Toplevel.close](toplevel.md).

Example:
```luau
Gravestone.close()
```

## Gravestone.loot

Definition:
```luau
function Gravestone.loot(max_fee: number?): (boolean, string?)
```
Empties the grave, which has to be loaded. Picks "Loot" first, and opens the interface only when something is left: pays the fee when it is at most `max_fee` (default 0, so it never pays unless told to), then takes the paid section before the free one.

Returns true once the grave is gone, else false and a reason: `Gravestone.FULL` when not everything fits (bank and come back), `Gravestone.UNPAID` when the fee is over `max_fee` or wasn't paid (the free items are still taken), or another text.

Example:
```luau
local looted, why = Gravestone.loot(50000)
if not looted then
	print(why == Gravestone.FULL, why)
end
```
