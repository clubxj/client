# SettingsSide

The settings side panel: reading the game client layout and switching it from the Display settings' layout dropdown.

```luau
local SettingsSide = require("@volcren/settings_side")
```

## Constants

Definition:
```luau
export type Layout = "fixed" | "resizable_classic" | "resizable_modern"

SettingsSide.GROUP = 116
SettingsSide.TITLE = 2
SettingsSide.DISPLAY_TAB = 67
SettingsSide.LAYOUT_DROPDOWN = 27
SettingsSide.LAYOUT_LIST = 40
SettingsSide.DISPLAY_TITLE = "Display Settings"

SettingsSide.ROOTS = { fixed = 548, resizable_classic = 161, resizable_modern = 164 }
SettingsSide.LAYOUT_OPTIONS = {
	fixed = "Fixed - Classic layout",
	resizable_classic = "Resizable - Classic layout",
	resizable_modern = "Resizable - Modern layout",
}
```
The panel, its title, the Display tab, the layout dropdown and its option list, each layout's root interface and its option text in the dropdown.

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
