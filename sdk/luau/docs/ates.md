# Ates

The Pendant of Ates map (group 879), opened by "Rub" on the pendant. Each of its six places is a button (children `FIRST_PLACE` to `LAST_PLACE`) whose order on the map is not the pendant's numbering, so places are read by their label ("2: Twilight Temple"). A locked place has no label and no "Teleport-to" action, so only unlocked places are listed. Buttons overlap on the map, so a place is clicked on its icon, and only after hovering shows "Teleport-to" for that place. `Transports.use_item` reads this map when the pendant opens it.

```luau
local Ates = require("@volcren/ates")
```

A `Destination` has `name` ("Twilight Temple"), `number` (its number on the pendant) and `icon` (the widget to click).

## Ates.is_open

Definition:
```luau
function Ates.is_open(): boolean
```
Whether the map is open.

Example:
```luau
print(Ates.is_open())
```

## Ates.destinations

Definition:
```luau
function Ates.destinations(): { Destination }?
```
The unlocked places, by their number on the pendant. Nil when the map isn't open.

Example:
```luau
for _, d in ipairs(Ates.destinations() or {}) do
	print(d.number, d.name)
end
```

## Ates.find

Definition:
```luau
function Ates.find(name: string): Destination?
```
The single unlocked place whose name contains `name`, case-insensitive. Nil when none or several match.

Example:
```luau
print(Ates.find("Twilight") ~= nil)
```

## Ates.select

Definition:
```luau
function Ates.select(name: string): boolean
```
Hovers the place's icon, clicks it once the menu offers "Teleport-to" for it, and waits for the map to close. False when not found or locked, when the hover shows anything else, or when the map is still open after `CLOSE_TIMEOUT_MS`. The trip isn't waited for.

Example:
```luau
print(Ates.select("Twilight Temple"))
```

## Ates.close_button

Definition:
```luau
function Ates.close_button(): Widget?
```
The map's close button, nil when the map isn't open.

Example:
```luau
print(Ates.close_button() ~= nil)
```

## Ates.close

Definition:
```luau
function Ates.close(key_probability: number?): boolean
```
Closes the map by its button, or by Escape with `key_probability`. True when it is closed, or wasn't open.

Example:
```luau
Ates.close()
```
