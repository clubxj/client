# Deathoffice

Death's Office (region 12633) and its collection interface (group 669): where items go when a gravestone expires, kept until collected. Entered through a Death's Domain at the player's respawn point and left by the Portal, which returns you to where you entered. The office isn't instanced, so `inside` is a plain region check.

```luau
local DeathOffice = require("@volcren/deathoffice")
```

Stored stacks are item container 636, up to 120. Items worth under 100k are free; the rest cost 5% of their value (2.5% for ironmen), taken from Death's Coffer, then the bank. **Nothing here pays unless asked:** `take_all` refuses a fee above `max_fee` (default 0), and `take` refuses any option that offers payment.

**Unverified:** this module has not run on the client. Unconfirmed until it does: the fee text (`fee` parses the first number after "fee" or "cost" in child 11 or the take-all button, ignoring percentages and "100k"), the menu options of the quantity, take and take-all buttons (anything starting "Take" that doesn't mention paying is accepted), whether X prompts on the button or on the item, grid cells indexed by container slot, the close button among the children of child 1, and that one respawn varbit is 1 at a time.

## Constants

Definition:
```luau
DeathOffice.GROUP = 669
DeathOffice.CONTAINER = 636
DeathOffice.REGION = 12633
DeathOffice.CAPACITY = 120
DeathOffice.FRAME = 1
DeathOffice.ITEMS = 3
DeathOffice.ONE = 6
DeathOffice.FIVE = 7
DeathOffice.X = 8
DeathOffice.ALL = 9
DeathOffice.TAKE_ALL = 10
DeathOffice.INFO = 11
DeathOffice.FREE_BELOW = 100000
DeathOffice.FEE_RATE = 0.05
DeathOffice.DEATH = 9855
DeathOffice.PORTAL = 39549
DeathOffice.COLLECT_OPTION = "Collect"
DeathOffice.ENTER_OPTION = "Enter"
DeathOffice.PORTAL_OPTION = "Use"
DeathOffice.TAKE_PREFIX = "Take"
DeathOffice.CLOSE_OPTION = "Close"
DeathOffice.AMOUNT_QUERY = "Enter amount"
DeathOffice.ENTRANCES: { [string]: Entrance }
DeathOffice.DEFAULT_RESPAWN = "Lumbridge"
DeathOffice.OPEN_TIMEOUT_MS = 3000
DeathOffice.ENTER_TIMEOUT_MS = 10000
DeathOffice.LEAVE_TIMEOUT_MS = 10000
DeathOffice.HOVER_TIMEOUT_MS = 800
DeathOffice.PROMPT_TIMEOUT_MS = 1200
DeathOffice.AMOUNT_TIMEOUT_MS = 2500
DeathOffice.TAKE_TIMEOUT_MS = 4000
DeathOffice.POLL_MS = 50
DeathOffice.SETTLE_MS = 150
```
`ENTRANCES` maps each respawn point to its Death's Domain object ids, respawn tile and the varbit that is 1 while it is the respawn. Lumbridge has no varbit: it is the respawn when none is set. Prifddinas has none either and the SDK has no other way to tell it is chosen, so `respawn` never returns it and a Prifddinas respawn reads as Lumbridge.

## DeathOffice.respawn

Definition:
```luau
function DeathOffice.respawn(): string?
```
The current respawn point, a key of `ENTRANCES`, from the respawn varbits; nil when one can't be read.

Example:
```luau
print(DeathOffice.respawn())
```

## DeathOffice.inside

Definition:
```luau
function DeathOffice.inside(): boolean
```
Whether you are in Death's Office.

Example:
```luau
print(DeathOffice.inside())
```

## DeathOffice.enter

Definition:
```luau
function DeathOffice.enter(walk_options: Walker.WalkOptions?): boolean
```
Walks to the respawn point's tile with [Walker.walk](walker.md#walkerwalk) (raising as it does when there is no way), picks "Enter" on the nearest of its Death's Domain objects and waits until `inside`. True at once when inside.

Example:
```luau
if DeathOffice.enter({ near = 3 }) then
	DeathOffice.open()
end
```

## DeathOffice.is_open

Definition:
```luau
function DeathOffice.is_open(): boolean
```
Whether the collection interface is open.

Example:
```luau
print(DeathOffice.is_open())
```

## DeathOffice.wait_open

Definition:
```luau
function DeathOffice.wait_open(timeout_ms: number?): boolean
```
Polls `is_open` for up to `timeout_ms` (default `OPEN_TIMEOUT_MS`).

Example:
```luau
print(DeathOffice.wait_open())
```

## DeathOffice.open

Definition:
```luau
function DeathOffice.open(): boolean
```
Picks "Collect" on Death and waits for the interface. False, logged, when Death isn't in sight or nothing opens.

Example:
```luau
print(DeathOffice.open())
```

## DeathOffice.items

Definition:
```luau
function DeathOffice.items(): { ItemSlot }?
```
The stored stacks (`slot`, `id`, `quantity`), slot 0 first; nil when the interface isn't open.

Example:
```luau
for _, stored in ipairs(DeathOffice.items() or {}) do
	print(stored.slot, stored.id, stored.quantity)
end
```

## DeathOffice.fee

Definition:
```luau
function DeathOffice.fee(): number?
```
The fee the interface shows, nil when it isn't open or no fee is found. Read, not computed.

Example:
```luau
print(DeathOffice.fee())
```

## DeathOffice.cell

Definition:
```luau
function DeathOffice.cell(slot: number): Widget?
```
The grid cell showing container slot `slot`, nil when it isn't shown.

Example:
```luau
local cell = DeathOffice.cell(0)
```

## DeathOffice.slot

Definition:
```luau
function DeathOffice.slot(item: Item.Item | { Item.Item }): number?
```
The container slot of the first stored stack of `item` (ids or names), nil when none is stored.

Example:
```luau
print(DeathOffice.slot("Abyssal whip"))
```

## DeathOffice.take

Definition:
```luau
function DeathOffice.take(item: Item.Item | { Item.Item }, quantity: number | "all", max_fee: number?): boolean
```
Refuses, logged, when the fee for what it would take is above `max_fee` (default 0) or can't be told; see `take_all`. Then selects the 1, 5, X or All quantity button and clicks the first stored stack of `item`, typing the amount when X asks for it. A quantity at or above what is stored takes all. Refuses, logged, when the hovered option doesn't start with "Take", offers payment or shows another amount; an X set earlier to another amount is taken as set when neither the option nor a prompt shows it. True once less of the item is stored.

Example:
```luau
DeathOffice.take("Shark", 10)
DeathOffice.take({ "Rune platebody", "Rune platelegs" }, "all")
```

## DeathOffice.take_all

Definition:
```luau
function DeathOffice.take_all(max_fee: number?): boolean
```
Clicks the take-all button. The office charges `FEE_RATE` of the value of each item worth `FREE_BELOW` or more whatever the option says, so the fee is `fee()` when the interface shows one, else that rule over [ItemData.prices](item_data.md), which overestimates for ironmen. Refuses, logged, when that fee is above `max_fee` (default 0) or can't be told because a price is unknown, or when the button offers payment for more than `max_fee` or an amount it can't read. True once fewer stacks are stored, which can be fewer than all when the inventory fills; at once when none are.

Example:
```luau
if DeathOffice.open() then
	DeathOffice.take_all(50000)
end
```

## DeathOffice.close_button

Definition:
```luau
function DeathOffice.close_button(): Widget?
```
The close button, nil when the interface isn't open.

Example:
```luau
print(DeathOffice.close_button() ~= nil)
```

## DeathOffice.close

Definition:
```luau
function DeathOffice.close(key_probability: number?): boolean
```
Closes the interface by Escape (chance `key_probability`, nil or 0 uses the biometric default) or the close button; see [Toplevel.close](toplevel.md).

Example:
```luau
DeathOffice.close(0.5)
```

## DeathOffice.leave

Definition:
```luau
function DeathOffice.leave(): boolean
```
Closes the interface if open, picks "Use" on the Portal and waits until not `inside`. True at once when outside.

Example:
```luau
DeathOffice.leave()
```
