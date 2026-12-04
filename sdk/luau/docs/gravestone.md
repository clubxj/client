# Gravestone

The grave a death leaves (interface group 672 and the grave NPC), so a script can take its items back before the timer runs out; what isn't taken goes to Death's Office when it does.

```luau
local Gravestone = require("@volcren/gravestone")
```

The items are item container 525, which deathbanks' retrieval interface (group 602) also uses, so it is read only while 672 is open. Items under 100k each are free; the rest cost a fee, taken from Death's Coffer and then the bank. **Nothing is paid unless asked:** `max_fee` defaults to 0 and a fee above it is never clicked. **The discard button (child 17) deletes the items; nothing here clicks it.** Only the owner's grave offers "Loot", which works from up to 7 tiles with line of sight. This module hasn't run on the client yet: the cosmetic grave NPC ids, the close button being child 3 itself, the fee text and how the two grids show the container's slots are unconfirmed.

## Constants

Definition:
```luau
Gravestone.GROUP = 672
Gravestone.CONTAINER = 525
Gravestone.DURATION_VARBIT = 10465
Gravestone.CLOSE = 3
Gravestone.FREE_ITEMS = 6
Gravestone.FREE_BUTTON = 8
Gravestone.FEE = 12
Gravestone.PAID_ITEMS = 13
Gravestone.PAY_BUTTON = 15
Gravestone.DISCARD = 17
Gravestone.NPC_FIRST = 9856
Gravestone.NPC_LAST = 10367
Gravestone.LOOT_OPTION = "Loot"
Gravestone.OPEN_TIMEOUT_MS = 3000
Gravestone.HOVER_TIMEOUT_MS = 800
Gravestone.TAKE_TIMEOUT_MS = 4000
Gravestone.POLL_MS = 50
Gravestone.SETTLE_MS = 150
```
`DURATION_VARBIT` counts game ticks, 1500 (15 minutes) at respawn and 0 once looted or expired. The grave NPCs are 9856 (basic), 9857 (angel) and their cosmetic variants, 9858–10112 basic and 10113–10367 angel.

## Gravestone.ticks_left

Definition:
```luau
function Gravestone.ticks_left(): number
```
Game ticks until the grave expires; 0 when there is none or the varbit is unreadable.

Example:
```luau
print(Gravestone.ticks_left() * 0.6, "seconds left")
```

## Gravestone.exists

Definition:
```luau
function Gravestone.exists(): boolean
```
Whether a grave of the player's is out there.

Example:
```luau
print(Gravestone.exists())
```

## Gravestone.find

Definition:
```luau
function Gravestone.find(): Npc?
```
The nearest loaded grave whose NPC type offers "Loot" (by `Npcs.options`), nil when none is loaded.

Example:
```luau
local grave = Gravestone.find()
print(grave and grave.x, grave and grave.y)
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
Polls `is_open` for up to `timeout_ms` (default `OPEN_TIMEOUT_MS`).

Example:
```luau
print(Gravestone.wait_open())
```

## Gravestone.open

Definition:
```luau
function Gravestone.open(): boolean
```
Picks "Loot" on `find()` and waits for the interface; true at once when it is already open.

Example:
```luau
if Gravestone.exists() then
	Gravestone.open()
end
```

## Gravestone.close

Definition:
```luau
function Gravestone.close(key_probability: number?): boolean
```
Closes the interface, leaving the grave as it is, by Escape (chance `key_probability`, nil or 0 uses the biometric default) or the close button; see [Toplevel.close](toplevel.md).

Example:
```luau
Gravestone.close(0.5)
```

## Gravestone.free_items

Definition:
```luau
function Gravestone.free_items(): { ItemSlot }?
```
The container stacks the free grid shows (`slot`, `id`, `quantity`), lowest slot first; nil when the interface isn't open. Each grid cell is matched to a container stack by item id and quantity.

Example:
```luau
for _, stack in ipairs(Gravestone.free_items() or {}) do
	print(stack.slot, stack.id, stack.quantity)
end
```

## Gravestone.paid_items

Definition:
```luau
function Gravestone.paid_items(): { ItemSlot }?
```
The container stacks the paid grid shows, as `free_items`.

Example:
```luau
print(#(Gravestone.paid_items() or {}))
```

## Gravestone.fee

Definition:
```luau
function Gravestone.fee(): number?
```
The fee the interface shows for the paid items, nil when it isn't open or shows no number.

Example:
```luau
print(Gravestone.fee())
```

## Gravestone.take_free

Definition:
```luau
function Gravestone.take_free(): boolean
```
Clicks the free button once the hovered menu offers the button's own option. True once the free stacks have left the container, the interface closed or the grave is gone, and at once when there are none.

Example:
```luau
if Gravestone.open() then
	Gravestone.take_free()
end
```

## Gravestone.take_paid

Definition:
```luau
function Gravestone.take_paid(max_fee: number?): boolean
```
As `take_free` with the pay button, which spends the fee. Logs and returns false without clicking when `fee()` can't be read or is above `max_fee` (default 0).

Example:
```luau
Gravestone.take_paid(100000)
```

## Gravestone.take_all

Definition:
```luau
function Gravestone.take_all(max_fee: number?): boolean
```
`take_free`, then `take_paid(max_fee)` when paid items were shown.

Example:
```luau
if Gravestone.open() and not Gravestone.take_all() then
	Gravestone.close()
end
```
