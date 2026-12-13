--!strict
local Host = require("@volcren/host")
local widget = Host.widget
local varbit = Host.varbit
type Widget = Host.Widget
type ItemSlot = Host.ItemSlot
type Npc = Host.Npc
type NavTile = Host.NavTile
local Interact = require("@volcren/interact")
local Item = require("@volcren/item")
local Log = require("@volcren/log")
local Npcs = require("@volcren/npcs")
local Toplevel = require("@volcren/toplevel")
local Widgets = require("@volcren/widgets")

export type Section = "free" | "paid"

local Gravestone = {}

Gravestone.GROUP = 672
Gravestone.CONTAINER = 525
Gravestone.CLOSE = 3
Gravestone.GRID = { free = 6, paid = 13 }
Gravestone.BUTTON = { free = 8, paid = 15 }

Gravestone.INDEX_VARBIT = 10464
Gravestone.DURATION_VARBIT = 10465
Gravestone.DEATH_VARP = 3916
Gravestone.FEE_VARC = 399
Gravestone.COFFER_VARC = 400
Gravestone.TILE_VARC = 401
Gravestone.NPC_BASES = { 9857, 10112 }

Gravestone.MAP_GROUP = 595
Gravestone.MAP_CLOSE = { child = 37, index = 1 }
Gravestone.MAP_ORB = { group = 160, child = 49, option = "Floating World Map" }

Gravestone.LOOT_OPTION = "Loot"
Gravestone.CHECK_OPTION = "Check"
Gravestone.TAKE_ALL_OPTION = "Take-All"
Gravestone.TAKE_OPTION = "Take"
Gravestone.UNLOCK_OPTION = "Unlock"

Gravestone.FULL = "not everything fits in the inventory"
Gravestone.UNPAID = "the fee wasn't paid"

Gravestone.OPEN_TIMEOUT_MS = 5000
Gravestone.LOOT_TIMEOUT_MS = 3000
Gravestone.TAKE_TIMEOUT_MS = 3000
Gravestone.UNLOCK_TIMEOUT_MS = 4000
Gravestone.MAP_TIMEOUT_MS = 4000
Gravestone.POLL_MS = 50

local function unpack_tile(coord: number?): NavTile?
	if coord == nil or coord <= 0 then
		return nil
	end
	return { x = bit32.extract(coord, 14, 14), y = bit32.extract(coord, 0, 14), plane = bit32.extract(coord, 28, 2) }
end

function Gravestone.exists(): boolean
	return (varbit(Gravestone.INDEX_VARBIT) or 0) > 0
end

function Gravestone.ticks_left(): number
	return if Gravestone.exists() then varbit(Gravestone.DURATION_VARBIT) or 0 else 0
end

function Gravestone.death_tile(): NavTile?
	return unpack_tile(Host.varp(Gravestone.DEATH_VARP))
end

local function map_close_button(): Widget?
	return Widgets.shown_child(Gravestone.MAP_GROUP, Gravestone.MAP_CLOSE.child, Gravestone.MAP_CLOSE.index)
end

function Gravestone.locate(): NavTile?
	if not Gravestone.exists() then
		return nil
	end
	local orb = Gravestone.MAP_ORB
	local button = widget(orb.group, orb.child)
	if not Toplevel.is_open(Gravestone.MAP_GROUP) then
		if button == nil or button.hidden or not Interact.with(button, orb.option, nil, false) then
			Log.log("Gravestone", "couldn't open the world map")
			return nil
		end
	end
	local tile: NavTile? = nil
	Widgets.wait_for(function(): boolean
		if Toplevel.is_open(Gravestone.MAP_GROUP) then
			tile = unpack_tile(Host.varc(Gravestone.TILE_VARC))
		end
		return tile ~= nil
	end, Gravestone.MAP_TIMEOUT_MS, Gravestone.POLL_MS)
	Widgets.wait_for(function(): boolean
		return map_close_button() ~= nil
	end, Gravestone.MAP_TIMEOUT_MS, Gravestone.POLL_MS)
	if not Toplevel.close(Gravestone.MAP_GROUP, map_close_button) then
		Log.log("Gravestone", "couldn't close the world map")
	end
	if tile == nil then
		Log.log("Gravestone", "the world map didn't show the grave")
	end
	return tile
end

function Gravestone.npc(): Npc?
	local index = varbit(Gravestone.INDEX_VARBIT) or 0
	if index == 0 then
		return nil
	end
	for _, npc in ipairs(Host.npcs() or {}) do
		for _, base in Gravestone.NPC_BASES do
			if npc.id == base + index then
				return npc
			end
		end
	end
	return nil
end

function Gravestone.is_open(): boolean
	return Toplevel.is_open(Gravestone.GROUP)
end

function Gravestone.wait_open(timeout_ms: number?): boolean
	return Widgets.wait_for(function(): boolean
		return Gravestone.is_open() and Gravestone.fee() ~= nil
	end, timeout_ms or Gravestone.OPEN_TIMEOUT_MS, Gravestone.POLL_MS)
end

function Gravestone.open(): boolean
	if Gravestone.is_open() then
		return Gravestone.wait_open()
	end
	local npc = Gravestone.npc()
	if npc == nil or not Npcs.interact(npc, Gravestone.CHECK_OPTION) then
		return false
	end
	return Gravestone.wait_open()
end

local function open_varc(id: number): number?
	local value = if Gravestone.is_open() then Host.varc(id) else nil
	return if value and value >= 0 then value else nil
end

function Gravestone.fee(): number?
	return open_varc(Gravestone.FEE_VARC)
end

function Gravestone.coffer(): number?
	return open_varc(Gravestone.COFFER_VARC)
end

function Gravestone.items(): { ItemSlot }?
	if not Gravestone.is_open() then
		return nil
	end
	local held: { ItemSlot } = {}
	for _, slot in ipairs(Host.item_container(Gravestone.CONTAINER) or {}) do
		if slot.id > 0 then
			table.insert(held, slot)
		end
	end
	return held
end

function Gravestone.cells(section: Section): { Widget }
	local cells: { Widget } = {}
	if Gravestone.is_open() then
		for _, cell in ipairs(Host.widget_children(Gravestone.GROUP, Gravestone.GRID[section]) or {}) do
			if not cell.hidden and cell.item_id > 0 then
				table.insert(cells, cell)
			end
		end
	end
	return cells
end

local function total(): number
	local sum = 0
	for _, slot in ipairs(Gravestone.items() or {}) do
		sum += slot.quantity
	end
	return sum
end

local function taken(before: number): boolean
	return Widgets.wait_for(function(): boolean
		return not Gravestone.exists() or (Gravestone.is_open() and total() < before)
	end, Gravestone.TAKE_TIMEOUT_MS, Gravestone.POLL_MS)
end

function Gravestone.unlock(max_fee: number): boolean
	local fee = Gravestone.fee()
	if fee == nil then
		return false
	end
	if fee == 0 then
		return true
	end
	if fee > max_fee then
		Log.log("Gravestone", `the fee is {fee} coins, over the limit of {max_fee}`)
		return false
	end
	local button = widget(Gravestone.GROUP, Gravestone.BUTTON.paid)
	if button == nil or button.hidden or not Interact.with(button, Gravestone.UNLOCK_OPTION, nil, false) then
		return false
	end
	local paid = Widgets.wait_for(function(): boolean
		return Gravestone.fee() == 0
	end, Gravestone.UNLOCK_TIMEOUT_MS, Gravestone.POLL_MS)
	Log.log("Gravestone", if paid then `paid the fee of {fee} coins` else `the fee of {fee} coins wasn't paid`)
	return paid
end

function Gravestone.take_all(section: Section): boolean
	if #Gravestone.cells(section) == 0 then
		return Gravestone.is_open() or not Gravestone.exists()
	end
	if section == "paid" and Gravestone.fee() ~= 0 then
		return false
	end
	local before = total()
	local button = widget(Gravestone.GROUP, Gravestone.BUTTON[section])
	if button == nil or button.hidden or not Interact.with(button, Gravestone.TAKE_ALL_OPTION, nil, false) then
		return false
	end
	return taken(before)
end

function Gravestone.take(item: Item.Item | { Item.Item }): boolean
	local matcher = Item.matcher(item)
	for _, section: Section in { "free", "paid" } :: { Section } do
		for _, cell in ipairs(Gravestone.cells(section)) do
			if Item.matches(matcher, cell.item_id, Host.item_name(cell.item_id)) then
				if section == "paid" and Gravestone.fee() ~= 0 then
					return false
				end
				local before = total()
				return Interact.with(cell, Gravestone.TAKE_OPTION, nil, false) and taken(before)
			end
		end
	end
	return false
end

function Gravestone.close_button(): Widget?
	local button = if Gravestone.is_open() then widget(Gravestone.GROUP, Gravestone.CLOSE) else nil
	return if button and not button.hidden then button else nil
end

function Gravestone.close(key_probability: number?): boolean
	return Toplevel.close(Gravestone.GROUP, Gravestone.close_button, key_probability)
end

local function emptied(timeout_ms: number): boolean
	return Widgets.wait_for(function(): boolean
		return not Gravestone.exists()
	end, timeout_ms, Gravestone.POLL_MS)
end

function Gravestone.loot(max_fee: number?): (boolean, string?)
	if not Gravestone.exists() then
		return false, "there is no grave"
	end
	if not Gravestone.is_open() then
		local npc = Gravestone.npc()
		if npc == nil then
			return false, "the grave isn't nearby"
		end
		if Npcs.interact(npc, Gravestone.LOOT_OPTION) and emptied(Gravestone.LOOT_TIMEOUT_MS) then
			return true, nil
		end
	end
	if not Gravestone.open() then
		return false, "the grave didn't open"
	end
	local unlocked = #Gravestone.cells("paid") == 0 or Gravestone.unlock(max_fee or 0)
	for _, section: Section in { "paid", "free" } :: { Section } do
		if section == "free" or unlocked then
			Gravestone.take_all(section)
		end
	end
	if emptied(Gravestone.POLL_MS) then
		return true, nil
	end
	Gravestone.close()
	return false, if unlocked then Gravestone.FULL else Gravestone.UNPAID
end

return Gravestone
