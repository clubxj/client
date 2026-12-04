# Itemretrieval

The item retrieval interface (group 602) every deathbank uses: items a death in an instance left with that instance's keeper, opened by the keeper's option (such as "Collect"). Priestess Zul-Gwenwynig after a Zulrah death is one keeper (find her by NPC id 2124; she has no name in the NPC list). Only Zulrah's keeper has been seen on the client; the others are assumed to open the same interface.

```luau
local ItemRetrieval = require("@volcren/itemretrieval")
```

Kept stacks are item container 525, one grid cell per slot; the gravestone interface (672) shares it, so the stacks are this interface's only while it is open. Until the keeper's fee is paid, the Take-All button offers the fee option first (paid from the bank). **"Discard-All" (child 10) deletes the items; nothing here clicks it.** With nothing kept, "Collect" opens nothing.

## Constants

Definition:
```luau
ItemRetrieval.GROUP = 602
ItemRetrieval.CONTAINER = 525
ItemRetrieval.FRAME = 1
ItemRetrieval.TITLE_INDEX = 1
ItemRetrieval.CLOSE_INDEX = 11
ItemRetrieval.GRID = 3
ItemRetrieval.TAKE_ALL = 6
ItemRetrieval.SUMMARY = 14
ItemRetrieval.FEE = 15
ItemRetrieval.TAKE_OPTION = "Take-All"
ItemRetrieval.OPEN_TIMEOUT_MS = 3000
ItemRetrieval.HOVER_TIMEOUT_MS = 800
ItemRetrieval.TAKE_TIMEOUT_MS = 4000
ItemRetrieval.UNLOCK_TIMEOUT_MS = 4000
ItemRetrieval.POLL_MS = 50
ItemRetrieval.SETTLE_MS = 150
```
Group and container; frame plus the title and close button's child indices; grid, Take-All button, summary and fee text components; the take option; and wait lengths.

## ItemRetrieval.is_open

Definition:
```luau
function ItemRetrieval.is_open(): boolean
```
Whether the interface is open.

Example:
```luau
print(ItemRetrieval.is_open())
```

## ItemRetrieval.wait_open

Definition:
```luau
function ItemRetrieval.wait_open(timeout_ms: number?): boolean
```
Polls `is_open` for up to `timeout_ms` (default `OPEN_TIMEOUT_MS`).

Example:
```luau
print(ItemRetrieval.wait_open())
```

## ItemRetrieval.title

Definition:
```luau
function ItemRetrieval.title(): string?
```
The title (such as `Zul-Gwenwynig's Item Retrieval Service`), nil when the interface isn't open.

Example:
```luau
print(ItemRetrieval.title())
```

## ItemRetrieval.items

Definition:
```luau
function ItemRetrieval.items(): { ItemSlot }?
```
The kept stacks (`slot`, `id`, `quantity`), slot 0 first; nil when the interface isn't open.

Example:
```luau
for _, kept in ipairs(ItemRetrieval.items() or {}) do
	print(kept.slot, kept.id, kept.quantity)
end
```

## ItemRetrieval.count

Definition:
```luau
function ItemRetrieval.count(): number?
```
How many stacks are kept; nil when the interface isn't open.

Example:
```luau
print(ItemRetrieval.count())
```

## ItemRetrieval.value

Definition:
```luau
function ItemRetrieval.value(): number?
```
The interface's "Guide value" of the kept items, nil when it isn't open or shows none.

Example:
```luau
print(ItemRetrieval.value())
```

## ItemRetrieval.fee

Definition:
```luau
function ItemRetrieval.fee(): number?
```
The keeper's fee shown by the fee text (child 15), nil when it is hidden, shows no number or the interface isn't open. This child hasn't been checked on the client.

Example:
```luau
print(ItemRetrieval.fee())
```

## ItemRetrieval.cell

Definition:
```luau
function ItemRetrieval.cell(slot: number): Widget?
```
The grid cell showing container slot `slot`, nil when it isn't shown.

Example:
```luau
local cell = ItemRetrieval.cell(0)
```

## ItemRetrieval.slot

Definition:
```luau
function ItemRetrieval.slot(item: Item.Item | { Item.Item }): number?
```
The container slot of the first kept stack of `item` (ids or names), nil when none is kept.

Example:
```luau
print(ItemRetrieval.slot("Rune platebody"))
```

## ItemRetrieval.take_all

Definition:
```luau
function ItemRetrieval.take_all(max_fee: number?): boolean
```
Clicks the Take-All button. If it offers an option containing "unlock" or "pay", clicks that first (spending coins) only when `fee()` is at or below `max_fee` (default 0, so nothing is paid unless the caller asks) and waits for Take-All. A fee above `max_fee`, a fee that can't be read, or any other option is logged and returns false without clicking. True once fewer stacks are kept, or at once when none are.

Example:
```luau
if ItemRetrieval.wait_open() then
	ItemRetrieval.take_all(100000)
end
```

## ItemRetrieval.take

Definition:
```luau
function ItemRetrieval.take(item: Item.Item | { Item.Item }): boolean
```
Clicks "Take-All" on the cell of the first kept stack of `item`. False when none is kept or nothing was taken.

Example:
```luau
ItemRetrieval.take({ "Toxic blowpipe", "Trident of the swamp" })
```

## ItemRetrieval.close_button

Definition:
```luau
function ItemRetrieval.close_button(): Widget?
```
The close button, nil when the interface isn't open.

Example:
```luau
print(ItemRetrieval.close_button() ~= nil)
```

## ItemRetrieval.close

Definition:
```luau
function ItemRetrieval.close(key_probability: number?): boolean
```
Closes the interface, leaving the rest kept, by Escape (chance `key_probability`, nil or 0 uses the biometric default) or the close button; see [Toplevel.close](toplevel.md).

Example:
```luau
ItemRetrieval.close(0.5)
```
