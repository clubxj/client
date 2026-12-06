--!strict
local Host = require("@volcren/host")
local widget = Host.widget
type Widget = Host.Widget
local Log = require("@volcren/log")
local Mouse = require("@volcren/mouse")
local Random = require("@volcren/random")
local SidePanels = require("@volcren/side_panels")
local Widgets = require("@volcren/widgets")

export type Layout = "fixed" | "resizable_classic" | "resizable_modern"

local SettingsSide = {
	GROUP = 116,
	TITLE = 2,
	DISPLAY_TAB = 67,
	LAYOUT_DROPDOWN = 27,
	LAYOUT_LIST = 40,
	DISPLAY_TITLE = "Display Settings",
}

SettingsSide.ROOTS = {
	fixed = 548,
	resizable_classic = 161,
	resizable_modern = 164,
}

SettingsSide.LAYOUT_OPTIONS = {
	fixed = "Fixed - Classic layout",
	resizable_classic = "Resizable - Classic layout",
	resizable_modern = "Resizable - Modern layout",
}

local POLL_MS = 100
local OPEN_TIMEOUT_MS = 1800
local SWITCH_TIMEOUT_MS = 4000
local SETTLE_MS = { 150, 450 }

function SettingsSide.is_open(): boolean
	return SidePanels.is_open(SidePanels.SETTINGS_SIDE)
end

function SettingsSide.layout(): Layout?
	local root = Host.game_state().root_interface
	for layout: Layout, id in SettingsSide.ROOTS do
		if id == root then
			return layout
		end
	end
	return nil
end

function SettingsSide.shows_display(): boolean
	if not SettingsSide.is_open() then
		return false
	end
	local title = widget(SettingsSide.GROUP, SettingsSide.TITLE)
	return title ~= nil and title.text == SettingsSide.DISPLAY_TITLE
end

function SettingsSide.open_display(): boolean
	if SettingsSide.shows_display() then
		return true
	end
	if not SidePanels.open(SidePanels.SETTINGS_SIDE) then
		return false
	end
	if SettingsSide.shows_display() then
		return true
	end
	if not Widgets.click(SettingsSide.GROUP, SettingsSide.DISPLAY_TAB) then
		Log.log("SettingsSide", "the display tab isn't available")
		return false
	end
	if Widgets.wait_until(SettingsSide.shows_display, OPEN_TIMEOUT_MS, POLL_MS) then
		return true
	end
	Log.log("SettingsSide", "the display settings didn't open")
	return false
end

local function list_open(): boolean
	local list = widget(SettingsSide.GROUP, SettingsSide.LAYOUT_LIST)
	return list ~= nil and not list.hidden
end

local function option(text: string): Widget?
	for _, k in Host.widget_children(SettingsSide.GROUP, SettingsSide.LAYOUT_LIST) or {} do
		if k.text == text and not k.hidden then
			return k
		end
	end
	return nil
end

function SettingsSide.set_layout(layout: Layout): boolean
	local root = SettingsSide.ROOTS[layout]
	if root == nil then
		Log.log("SettingsSide", `unknown layout: {layout}`)
		return false
	end
	if SettingsSide.layout() == layout then
		return true
	end
	if not SettingsSide.open_display() then
		return false
	end
	if not list_open() then
		local dropdown = Widgets.shown_child(SettingsSide.GROUP, SettingsSide.LAYOUT_DROPDOWN, 1)
		if dropdown == nil then
			Log.log("SettingsSide", "the layout dropdown isn't available")
			return false
		end
		Mouse.click(dropdown)
		if not Widgets.wait_until(list_open, OPEN_TIMEOUT_MS, POLL_MS) then
			Log.log("SettingsSide", "the layout list didn't open")
			return false
		end
		Random.sleep(SETTLE_MS[1], SETTLE_MS[2])
	end
	local choice = option(SettingsSide.LAYOUT_OPTIONS[layout])
	if choice == nil then
		Log.log("SettingsSide", `the layout list has no {SettingsSide.LAYOUT_OPTIONS[layout]}`)
		return false
	end
	Mouse.click(choice)
	if
		Widgets.wait_until(function(): boolean
			return Host.game_state().root_interface == root
		end, SWITCH_TIMEOUT_MS, POLL_MS)
	then
		return true
	end
	Log.log("SettingsSide", `the layout didn't change to {layout}`)
	return false
end

return SettingsSide
