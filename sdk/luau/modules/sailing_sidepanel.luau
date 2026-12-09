--!strict
local Host = require("@volcren/host")
local widget = Host.widget
type Widget = Host.Widget
type MenuEntry = Host.MenuEntry
local Chat = require("@volcren/chat")
local Interact = require("@volcren/interact")
local Log = require("@volcren/log")
local Sailing = require("@volcren/sailing")
local SidePanels = require("@volcren/side_panels")
local Widgets = require("@volcren/widgets")

export type Section = "facilities" | "stats" | "crewmates"

local SailingSidepanel = {}

SailingSidepanel.GROUP = 937
SailingSidepanel.HEADER = 1
SailingSidepanel.COMBAT_INDEX = 11
SailingSidepanel.NAME = 2
SailingSidepanel.CONTROLS = 25
SailingSidepanel.COMBAT_GROUP = 593
SailingSidepanel.SAILING_CHILD = 48
SailingSidepanel.VIEW_OPTION = "View"
SailingSidepanel.SECTION_BUTTONS = table.freeze({
	facilities = 33,
	stats = 34,
	crewmates = 35,
} :: { [Section]: number })
SailingSidepanel.SECTION_OPTIONS = table.freeze({
	facilities = "Facilities",
	stats = "Stats",
	crewmates = "Crewmates",
} :: { [Section]: string })
SailingSidepanel.SECTIONS =
	table.freeze({ [0] = "facilities", [1] = "stats", [2] = "crewmates" } :: { [number]: Section })
SailingSidepanel.AVAILABLE_VARBIT = 19153
SailingSidepanel.SHOWN_VARBIT = 19151
SailingSidepanel.SECTION_VARBIT = 19152
SailingSidepanel.HP_VARBIT = 19181
SailingSidepanel.HP_MAX_VARBIT = 19177

SailingSidepanel.SWITCH_TIMEOUT_MS = 2400
SailingSidepanel.POLL_MS = 100

local function owns(group: number, child: number): (MenuEntry) -> boolean
	local id = group * 65536 + child
	return function(entry: MenuEntry): boolean
		return entry.id == id
	end
end

local function wait(check: () -> boolean): boolean
	return Widgets.wait_for(check, SailingSidepanel.SWITCH_TIMEOUT_MS, SailingSidepanel.POLL_MS)
end

function SailingSidepanel.is_available(): boolean
	return Host.varbit(SailingSidepanel.AVAILABLE_VARBIT) == 1
end

function SailingSidepanel.is_shown(): boolean
	return SailingSidepanel.is_available() and Host.varbit(SailingSidepanel.SHOWN_VARBIT) == 1
end

function SailingSidepanel.is_open(): boolean
	return SailingSidepanel.is_shown() and SidePanels.is_open(SidePanels.COMBAT_INTERFACE)
end

function SailingSidepanel.section(): Section?
	if not SailingSidepanel.is_available() then
		return nil
	end
	local value = Host.varbit(SailingSidepanel.SECTION_VARBIT)
	return if value == nil then nil else SailingSidepanel.SECTIONS[value]
end

function SailingSidepanel.hp(): (number?, number?)
	if not Sailing.is_aboard() then
		return nil, nil
	end
	return (Host.varbit(SailingSidepanel.HP_VARBIT)), (Host.varbit(SailingSidepanel.HP_MAX_VARBIT))
end

function SailingSidepanel.boat_name(): string?
	if not Sailing.is_aboard() or not SailingSidepanel.is_open() then
		return nil
	end
	local name = Widgets.shown_child(SailingSidepanel.GROUP, SailingSidepanel.NAME, 0)
	return if name and name.text then Chat.clean(name.text) else nil
end

local function toggle(group: number, child: number, button: Widget?, shown: boolean): boolean
	if button == nil or button.hidden then
		Log.log("SailingSidepanel", "the view button isn't shown")
		return false
	end
	if not Interact.with(button, SailingSidepanel.VIEW_OPTION, owns(group, child), false) then
		return false
	end
	if wait(function(): boolean
		return SailingSidepanel.is_shown() == shown
	end) then
		return true
	end
	Log.log("SailingSidepanel", `the {if shown then "sailing" else "combat"} view didn't show`)
	return false
end

function SailingSidepanel.open(): boolean
	if not SailingSidepanel.is_available() then
		Log.log("SailingSidepanel", "the sailing panel isn't available")
		return false
	end
	if not SidePanels.open(SidePanels.COMBAT_INTERFACE) then
		return false
	end
	if SailingSidepanel.is_shown() then
		return true
	end
	return toggle(
		SailingSidepanel.COMBAT_GROUP,
		SailingSidepanel.SAILING_CHILD,
		widget(SailingSidepanel.COMBAT_GROUP, SailingSidepanel.SAILING_CHILD),
		true
	)
end

function SailingSidepanel.open_combat(): boolean
	if not SidePanels.open(SidePanels.COMBAT_INTERFACE) then
		return false
	end
	if not SailingSidepanel.is_shown() then
		return true
	end
	return toggle(
		SailingSidepanel.GROUP,
		SailingSidepanel.HEADER,
		Widgets.shown_child(SailingSidepanel.GROUP, SailingSidepanel.HEADER, SailingSidepanel.COMBAT_INDEX),
		false
	)
end

function SailingSidepanel.open_section(section: Section): boolean
	if not SailingSidepanel.open() then
		return false
	end
	if SailingSidepanel.section() == section then
		return true
	end
	local child = SailingSidepanel.SECTION_BUTTONS[section]
	local button = widget(SailingSidepanel.GROUP, child)
	if button == nil or button.hidden then
		Log.log("SailingSidepanel", `the {section} button isn't shown`)
		return false
	end
	if
		not Interact.with(button, SailingSidepanel.SECTION_OPTIONS[section], owns(SailingSidepanel.GROUP, child), false)
	then
		return false
	end
	if wait(function(): boolean
		return SailingSidepanel.section() == section
	end) then
		return true
	end
	Log.log("SailingSidepanel", `the {section} section didn't open`)
	return false
end

return SailingSidepanel
