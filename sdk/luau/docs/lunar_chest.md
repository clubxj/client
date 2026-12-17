# LunarChest

The reward chest of the Moons of Peril (group 868), opened by "Claim" on the Lunar Chest in the shrine.

```luau
local LunarChest = require("@volcren/lunar_chest")
```

- **Claiming ends the round.** It rolls the rewards for the moons defeated since the last claim and brings all three back, so claim only when done fighting. The rewards stay in container 847 until they are taken.
- **"Discard-all" (child 23) destroys the rewards; nothing here clicks it.**
- "Bank-all" needs no free inventory slots.

## Constants

Definition:
```luau
LunarChest.GROUP = 868
LunarChest.CONTAINER = 847
LunarChest.FRAME = 1
LunarChest.CLOSE_INDEX = 11
LunarChest.BANK_ALL = 20
LunarChest.CHEST = 51346
LunarChest.CLAIM_OPTION = "Claim"
LunarChest.BANK_ALL_OPTION = "Bank-all"
LunarChest.OPEN_TIMEOUT_MS = 5000
LunarChest.BANK_TIMEOUT_MS = 3000
LunarChest.POLL_MS = 50
```
Interface group and item container; the frame with the close button's child index; the Bank-all button; the chest's object id; menu options; and wait lengths.

## LunarChest.is_open

Definition:
```luau
function LunarChest.is_open(): boolean
```
Whether the interface is open.

Example:
```luau
print(LunarChest.is_open())
```

## LunarChest.wait_open

Definition:
```luau
function LunarChest.wait_open(timeout_ms: number?): boolean
```
Waits up to `timeout_ms` (default `OPEN_TIMEOUT_MS`) for the interface to be open with its rewards loaded.

Example:
```luau
print(LunarChest.wait_open())
```

## LunarChest.open

Definition:
```luau
function LunarChest.open(): boolean
```
Claims from the chest, which has to be loaded, and waits for the rewards. True at once when the interface is already open.

Example:
```luau
if LunarChest.open() then
	LunarChest.bank_all()
end
```

## LunarChest.items

Definition:
```luau
function LunarChest.items(): { ItemSlot }?
```
The rewards still in the chest (`slot`, `id`, `quantity`). Nil when the interface isn't open.

Example:
```luau
for _, item in ipairs(LunarChest.items() or {}) do
	print(item.id, item.quantity)
end
```

## LunarChest.bank_all

Definition:
```luau
function LunarChest.bank_all(): boolean
```
Sends every reward to the bank. The game closes the interface once nothing is left. True when the chest is empty, false when it isn't open or something stayed.

Example:
```luau
if LunarChest.open() then
	print(LunarChest.bank_all())
end
```

## LunarChest.close_button

Definition:
```luau
function LunarChest.close_button(): Widget?
```
The close button, nil when the interface isn't open.

Example:
```luau
print(LunarChest.close_button() ~= nil)
```

## LunarChest.close

Definition:
```luau
function LunarChest.close(key_probability: number?): boolean
```
Closes the interface, leaving the rewards in the chest; see [Toplevel.close](toplevel.md).

Example:
```luau
LunarChest.close()
```
