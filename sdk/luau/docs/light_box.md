# LightBox

The light box from clue scrolls (interface 322, `light_puzzle`): 25 lights on a 5×5 grid and 8 buttons. Each button toggles a fixed set of lights, and the box is solved when every light is lit.

```luau
local LightBox = require("@volcren/light_box")
```

The lights are the 25 children of 322:3, row by row; a lit one shows item `LIT`. The buttons are 322:8 to 322:15, numbered 1 to 8 here. A board is a 25-bit number with bit `i` set when light `i` is lit.

The client doesn't say which lights a button toggles, so `solve` learns that by pressing. Pressing a button twice undoes it, so what counts is which buttons end up pressed an odd number of times. After each press it checks whether the buttons it has learned can light every light from the board as it is, and in the fewest presses. When they can, it presses those; when not, it tries the next untried button. A learned button that isn't part of the answer costs two presses and one that is costs one, so a box takes about 10 presses (15 at most) against 12 for pressing every button once to learn them all.

## Constants

Definition:
```luau
LightBox.GROUP = 322
LightBox.LIGHTS = 3
LightBox.FIRST_BUTTON = 8
LightBox.BUTTONS = 8
LightBox.LIGHT_COUNT = 25
LightBox.LIT = 20357
LightBox.ITEM = "Light box"
LightBox.OPEN = "Open"
LightBox.OPEN_TIMEOUT_MS = 5000
LightBox.PRESS_TIMEOUT_MS = 3000
LightBox.POLL_MS = 20
LightBox.ATTEMPTS = 3
```

Example:
```luau
print(LightBox.GROUP)
```

## LightBox.is_open

Definition:
```luau
function LightBox.is_open(): boolean
```
Whether the light box interface is open.

Example:
```luau
print(LightBox.is_open())
```

## LightBox.open

Definition:
```luau
function LightBox.open(): boolean
```
Opens the light box with `OPEN` on the item named `ITEM` in the inventory, and waits up to `OPEN_TIMEOUT_MS`. True at once when it is already open; false when no light box is carried or it didn't open.

Example:
```luau
print(LightBox.open())
```

## LightBox.state

Definition:
```luau
function LightBox.state(): number?
```
The open board, bit `i` set for each lit light. Nil when the box is closed or doesn't show 25 lights.

Example:
```luau
local lights = LightBox.state()
print(lights and string.format("%07x", lights))
```

## LightBox.is_solved

Definition:
```luau
function LightBox.is_solved(lights: number): boolean
```
Whether every light is lit.

Example:
```luau
local lights = LightBox.state()
print(lights ~= nil and LightBox.is_solved(lights))
```

## LightBox.plan

Definition:
```luau
function LightBox.plan(lights: number, effects: { [number]: number }): { number }?
```
The fewest buttons to press once each to light every light from `lights`, using only the buttons in `effects`, which maps a button (1 to 8) to the lights it toggles. Empty for a solved board; nil when the known buttons can't solve it.

Example:
```luau
print(#(LightBox.plan(0x1FFFFFE, { [3] = 1 }) or {}))
```

## LightBox.press

Definition:
```luau
function LightBox.press(button: number): (number?, number?)
```
Clicks `button` (1 to 8) and waits up to `PRESS_TIMEOUT_MS` for the lights to change. Returns the board after it and the lights it toggled; nil when the box is closed or no light changed.

Example:
```luau
local lights, toggled = LightBox.press(1)
print(lights, toggled)
```

## LightBox.solve

Definition:
```luau
function LightBox.solve(): boolean
```
Solves the open light box. It pauses before the first press, tries untried buttons in a random order with a longer pause after each, as a person checks what it did, and presses a planned answer in a random order. When a press changes nothing it plans again from the board as it is, and gives up after `ATTEMPTS` such presses in a row. Leaves the interface open. False when the box is closed or every button is learned and it still can't be solved.

Example:
```luau
if LightBox.open() then
	print(LightBox.solve())
end
```
