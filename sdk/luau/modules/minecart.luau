--!strict
local Host = require("@volcren/host")
local widget_children = Host.widget_children
type Widget = Host.Widget
type Loc = Host.Loc
local Biometrics = require("@volcren/biometrics")
local Keyboard = require("@volcren/keyboard")
local Log = require("@volcren/log")
local Minimenu = require("@volcren/minimenu")
local Mouse = require("@volcren/mouse")
local Objects = require("@volcren/objects")
local Random = require("@volcren/random")
local Toplevel = require("@volcren/toplevel")
local Walker = require("@volcren/walker")
local Widgets = require("@volcren/widgets")

local Minecart = {}

export type List = {
	group: number,
	title: number,
	title_index: number,
	list: number,
	close: number,
	close_index: number?,
}

Minecart.LISTS = {
	{ group = 187, title = 0, title_index = 1, list = 3, close = 4 },
	{ group = 947, title = 3, title_index = 3, list = 9, close = 3, close_index = 4 },
} :: { List }
Minecart.TITLE_PREFIX = "Minecart rides"
Minecart.LOCKED_COLOUR = "5f5f5f"
Minecart.CANCEL = "(Cancel)"
Minecart.OBJECT = "Minecart"
Minecart.OPTION = "Travel"

Minecart.KEY_CHANCE = 0.5

Minecart.OPEN_TIMEOUT_MS = 3000
Minecart.CONFIRM_TIMEOUT_MS = 4000
Minecart.POLL_MS = 50
Minecart.SETTLE_MS = { 250, 500 }

export type Stop =
	"Arceuus"
	| "Farming Guild"
	| "Hosidius South"
	| "Hosidius West"
	| "Kingstown"
	| "Kourend Woodland"
	| "Lovakengj"
	| "Mount Quidamortem"
	| "Northern Tundras"
	| "Port Piscarilius"
	| "Shayzien East"
	| "Shayzien West"

Minecart.Stop = table.freeze({
	Arceuus = "Arceuus",
	FarmingGuild = "Farming Guild",
	HosidiusSouth = "Hosidius South",
	HosidiusWest = "Hosidius West",
	Kingstown = "Kingstown",
	KourendWoodland = "Kourend Woodland",
	Lovakengj = "Lovakengj",
	MountQuidamortem = "Mount Quidamortem",
	NorthernTundras = "Northern Tundras",
	PortPiscarilius = "Port Piscarilius",
	ShayzienEast = "Shayzien East",
	ShayzienWest = "Shayzien West",
}) :: {
	Arceuus: "Arceuus",
	FarmingGuild: "Farming Guild",
	HosidiusSouth: "Hosidius South",
	HosidiusWest: "Hosidius West",
	Kingstown: "Kingstown",
	KourendWoodland: "Kourend Woodland",
	Lovakengj: "Lovakengj",
	MountQuidamortem: "Mount Quidamortem",
	NorthernTundras: "Northern Tundras",
	PortPiscarilius: "Port Piscarilius",
	ShayzienEast: "Shayzien East",
	ShayzienWest: "Shayzien West",
}

export type Destination = {
	key: string,
	name: string,
	available: boolean,
	row: Widget,
}

local function open_list(): List?
	for _, list in ipairs(Minecart.LISTS) do
		if Toplevel.is_open(list.group) then
			for _, child in ipairs(widget_children(list.group, list.title) or {}) do
				if
					child.index == list.title_index
					and string.sub(child.text or "", 1, #Minecart.TITLE_PREFIX) == Minecart.TITLE_PREFIX
				then
					return list
				end
			end
		end
	end
	return nil
end

function Minecart.is_open(): boolean
	return open_list() ~= nil
end

function Minecart.wait_open(timeout_ms: number?): boolean
	return Widgets.wait_for(Minecart.is_open, timeout_ms or Minecart.OPEN_TIMEOUT_MS, Minecart.POLL_MS)
end

local function split(text: string): (string?, string?, boolean)
	local locked = string.find(text, "<col=" .. Minecart.LOCKED_COLOUR .. ">", 1, true) ~= nil
	local plain = string.gsub(text, "<[^>]*>", "")
	local key, name = string.match(plain, "^%s*(%w):%s*(.-)%s*$")
	return key, name, locked
end

function Minecart.destinations(): { Destination }?
	local list = open_list()
	if list == nil then
		return nil
	end
	local rows = widget_children(list.group, list.list)
	if rows == nil then
		return nil
	end
	local found: { Destination } = {}
	for _, row in ipairs(rows) do
		if row.kind == 4 and not row.hidden and row.text ~= nil then
			local key, name, locked = split(row.text)
			if key ~= nil and name ~= nil and name ~= "" and name ~= Minecart.CANCEL then
				table.insert(found, { key = key, name = name, available = not locked, row = row })
			end
		end
	end
	table.sort(found, function(a: Destination, b: Destination)
		return a.row.y < b.row.y
	end)
	return found
end

function Minecart.names(available_only: boolean?): { string }?
	local all = Minecart.destinations()
	if all == nil then
		return nil
	end
	local names: { string } = {}
	for _, d in ipairs(all) do
		if d.available or not available_only then
			table.insert(names, d.name)
		end
	end
	return names
end

function Minecart.find(name: string): Destination?
	local all = Minecart.destinations()
	if all == nil then
		return nil
	end
	return Widgets.find_by_name(all, name, function(d: Destination): string?
		return d.name
	end)
end

function Minecart.key_code(d: Destination): number?
	local code = string.byte(string.upper(d.key))
	if code ~= nil and ((code >= 48 and code <= 57) or (code >= 65 and code <= 90)) then
		return code
	end
	return nil
end

local function gone(): boolean
	return Widgets.wait_for(function()
		return not Minecart.is_open()
	end, Minecart.CONFIRM_TIMEOUT_MS, Minecart.POLL_MS)
end

function Minecart.select(stop: Stop, key_probability: number?): string?
	local name: string = stop
	local d = Minecart.find(name)
	if d == nil then
		return nil
	end
	if not d.available then
		Log.log("Minecart", `{d.name} is locked`)
		return nil
	end
	local probability = if key_probability ~= nil and key_probability > 0
		then key_probability
		else Biometrics.random_double(Minecart.KEY_CHANCE)
	local code = Minecart.key_code(d)
	if code ~= nil and Random.chance(probability) then
		Keyboard.key_press(code)
		if gone() then
			return "key"
		end
		Log.log("Minecart", `key {d.key} to {d.name} left the list open`)
		if not Minecart.is_open() then
			return "key"
		end
		local refreshed = Minecart.find(name)
		if refreshed == nil then
			return nil
		end
		d = refreshed
	end
	Mouse.click(d.row)
	if gone() then
		return "click"
	end
	Log.log("Minecart", `clicking {d.name} left the list open`)
	return nil
end

function Minecart.close_button(): Widget?
	local list = open_list()
	if list == nil then
		return nil
	end
	if list.close_index == nil then
		local button = Host.widget(list.group, list.close)
		return if button ~= nil and not button.hidden then button else nil
	end
	return Widgets.shown_child(list.group, list.close, list.close_index)
end

function Minecart.close(key_probability: number?): boolean
	local list = open_list()
	if list == nil then
		return true
	end
	return Toplevel.close(
		list.group,
		Minecart.close_button,
		if key_probability ~= nil and key_probability > 0 then key_probability else nil
	)
end

function Minecart.nearest(): Loc?
	local me = Walker.position()
	if me == nil then
		return nil
	end
	return Objects.nearest_of({ Minecart.OBJECT }, me)
end

function Minecart.open(cart: Loc?, walk: boolean?): boolean
	if Minecart.is_open() then
		return true
	end
	if not Toplevel.escape_clear() then
		return false
	end
	local target = cart or Minecart.nearest()
	if target == nil then
		Log.log("Minecart", "no minecart around")
		return false
	end
	local picked: boolean
	if walk ~= false then
		picked = Objects.approach(target, Minecart.OPTION)
	else
		picked = Objects.interact(target, Minecart.OPTION)
	end
	if not picked then
		local uptext = Minimenu.uptext()
		if uptext == nil or not string.find(string.lower(uptext), "minecart", 1, true) then
			return false
		end
		if not Minimenu.select(Minecart.OPTION) then
			return false
		end
	end
	if not Minecart.wait_open() then
		return false
	end
	Random.sleep(Minecart.SETTLE_MS[1], Minecart.SETTLE_MS[2])
	return true
end

return Minecart
