# SettingsSide

The settings side panel: the game client layout, switched from the Display settings' dropdown, and PK skull prevention, switched from the Controls settings.

```luau
local SettingsSide = require("@volcren/settings_side")
```

## Constants

Definition:
```luau
export type Layout = "fixed" | "resizable_classic" | "resizable_modern"

SettingsSide.GROUP = 116
SettingsSide.TITLE = 2
SettingsSide.CONTROLS_TAB = 58
SettingsSide.DISPLAY_TAB = 67
SettingsSide.SKULL_PREVENTION = 5
SettingsSide.LAYOUT_DROPDOWN = 27
SettingsSide.LAYOUT_LIST = 40
SettingsSide.CONTROLS_TITLE = "Controls Settings"
SettingsSide.DISPLAY_TITLE = "Display Settings"
SettingsSide.SKULL_PREVENTION_VARBIT = 13131

SettingsSide.ROOTS = { fixed = 548, resizable_classic = 161, resizable_modern = 164 }
SettingsSide.LAYOUT_OPTIONS = {
	fixed = "Fixed - Classic layout",
	resizable_classic = "Resizable - Classic layout",
	resizable_modern = "Resizable - Modern layout",
}
```
The panel, its title, the Controls and Display tabs, the skull prevention button, the layout dropdown and its option list, the two tabs' titles, the varbit that is 1 while skull prevention is on, each layout's root interface and its option text in the dropdown.

## SettingsSide.is_open

Definition:
```luau
function SettingsSide.is_open(): boolean
```
Whether the settings tab is the open side panel.

Example:
```luau
local SettingsSide = require("@volcren/settings_side")

print(SettingsSide.is_open())
```

## SettingsSide.layout

Definition:
```luau
function SettingsSide.layout(): Layout?
```
The current layout, read from the root interface; nil when logged out or the root is none of the three.

Example:
```luau
local SettingsSide = require("@volcren/settings_side")

print(SettingsSide.layout()) -- resizable_classic
```

## SettingsSide.shows_display

Definition:
```luau
function SettingsSide.shows_display(): boolean
```
Whether the settings tab is open on its Display settings.

Example:
```luau
local SettingsSide = require("@volcren/settings_side")

print(SettingsSide.shows_display())
```

## SettingsSide.open_display

Definition:
```luau
function SettingsSide.open_display(): boolean
```
Opens the settings tab and its Display settings, true at once when already shown. False when either doesn't open.

Example:
```luau
local SettingsSide = require("@volcren/settings_side")

SettingsSide.open_display()
```

## SettingsSide.set_layout

Definition:
```luau
function SettingsSide.set_layout(layout: Layout): boolean
```
Switches the client to `layout` through the Display settings' dropdown and waits for the new root interface; true at once when already in it. Leaves the settings tab open.

Example:
```luau
local SettingsSide = require("@volcren/settings_side")

if SettingsSide.layout() ~= "fixed" then
	SettingsSide.set_layout("fixed")
end
```

## SettingsSide.prevents_skull

Definition:
```luau
function SettingsSide.prevents_skull(): boolean?
```
Whether PK skull prevention is on, which stops attacks on players that would give you a skull. Read from the varbit, so the tab can be closed; nil when it can't be read.

Example:
```luau
local SettingsSide = require("@volcren/settings_side")

print(SettingsSide.prevents_skull())
```

## SettingsSide.set_skull_prevention

Definition:
```luau
function SettingsSide.set_skull_prevention(on: boolean): boolean
```
Turns PK skull prevention on or off in the Controls settings and waits for it to change; true at once when already so. Leaves the settings tab open.

Example:
```luau
local SettingsSide = require("@volcren/settings_side")

SettingsSide.set_skull_prevention(true)
```
