--!strict
local Host = require("@volcren/host")
local menu = Host.menu
local widget = Host.widget
local widget_children = Host.widget_children
local item_container = Host.item_container
local sleep = Host.sleep
type Npc = Host.Npc
type Widget = Host.Widget
type ItemSlot = Host.ItemSlot
local Log = require("@volcren/log")
local Mouse = require("@volcren/mouse")
local Npcs = require("@volcren/npcs")
local Player = require("@volcren/player")
local Toplevel = require("@volcren/toplevel")
local Varbits = require("@volcren/varbits")
local Widgets = require("@volcren/widgets")

local Gravestone = {}

Gravestone.GROUP = 672
Gravestone.CONTAINER = 525
Gravestone.DURATION_VARBIT = 10465
Gravestone.CLOSE = 3
Gravestone.FREE_ITEMS = 6
Gravestone.FREE_BUTTON = 8
Gravestone.FEE = 12
Gravestone.PAID_ITEMS = 13
Gravestone.PAY_BUTTON = 15
Gravestone.DISCARD = 17
Gravestone.NPC_FIRST = 9856
Gravestone.NPC_LAST = 10367
Gravestone.LOOT_OPTION = "Loot"

Gravestone.OPEN_TIMEOUT_MS = 3000
Gravestone.HOVER_TIMEOUT_MS = 800
Gravestone.TAKE_TIMEOUT_MS = 4000
Gravestone.POLL_MS = 50
Gravestone.SETTLE_MS = 150

function Gravestone.ticks_left(): number
	return Varbits.get(Gravestone.DURATION_VARBIT) or 0
end

function Gravestone.exists(): boolean
	return Gravestone.ticks_left() > 0
end

local function lootable(id: number, known: { [number]: boolean }): boolean
	local cached = known[id]
	if cached ~= nil then
		return cached
	end
	local offers = table.find(Npcs.options(id) or {}, Gravestone.LOOT_OPTION) ~= nil
	known[id] = offers
	return offers
end

function Gravestone.find(): Npc?
	local here = Player.position()
	local all = Npcs.find()
	if here == nil or all == nil then
		return nil
	end
	local known: { [number]: boolean } = {}
	local best: Npc? = nil
	local best_distance = math.huge
	for _, npc in ipairs(all) do
		if npc.id >= Gravestone.NPC_FIRST and npc.id <= Gravestone.NPC_LAST and lootable(npc.id, known) then
			local d = Npcs.distance(npc, here)
			if d < best_distance then
				best, best_distance = npc, d
			end
		end
	end
	return best
end

function Gravestone.is_open(): boolean
	return Toplevel.is_open(Gravestone.GROUP)
end

function Gravestone.wait_open(timeout_ms: number?): boolean
	return Widgets.wait_for(Gravestone.is_open, timeout_ms or Gravestone.OPEN_TIMEOUT_MS, Gravestone.POLL_MS)
end

function Gravestone.open(): boolean
	if Gravestone.is_open() then
		return true
	end
	local grave = Gravestone.find()
	if grave == nil then
		Log.log("Gravestone", "no grave offering Loot is loaded")
		return false
	end
	if not Npcs.interact(grave, Gravestone.LOOT_OPTION) then
		Log.log("Gravestone", `couldn't pick {Gravestone.LOOT_OPTION} on the grave`)
		return false
	end
	return Gravestone.wait_open()
end

local function close_button(): Widget?
	if not Gravestone.is_open() then
		return nil
	end
	local button = widget(Gravestone.GROUP, Gravestone.CLOSE)
	if button == nil or button.hidden then
		return nil
	end
	return button
end

function Gravestone.close(key_probability: number?): boolean
	return Toplevel.close(
		Gravestone.GROUP,
		close_button,
		if key_probability ~= nil and key_probability > 0 then key_probability else nil
	)
end

local function grid(child: number): { ItemSlot }?
	if not Gravestone.is_open() then
		return nil
	end
	local cells = widget_children(Gravestone.GROUP, child)
	local stacks = item_container(Gravestone.CONTAINER)
	if cells == nil or stacks == nil then
		return nil
	end
	local claimed: { [number]: boolean } = {}
	local function claim(id: number, quantity: number?): ItemSlot?
		for _, stack in ipairs(stacks) do
			if not claimed[stack.slot] and stack.id == id and (quantity == nil or stack.quantity == quantity) then
				claimed[stack.slot] = true
				return stack
			end
		end
		return nil
	end
	local shown: { ItemSlot } = {}
	for _, cell in ipairs(cells) do
		if not cell.hidden and cell.item_id > 0 then
			local stack = claim(cell.item_id, cell.item_quantity) or claim(cell.item_id, nil)
			if stack then
				table.insert(shown, stack)
			end
		end
	end
	table.sort(shown, function(a: ItemSlot, b: ItemSlot): boolean
		return a.slot < b.slot
	end)
	return shown
end

function Gravestone.free_items(): { ItemSlot }?
	return grid(Gravestone.FREE_ITEMS)
end

function Gravestone.paid_items(): { ItemSlot }?
	return grid(Gravestone.PAID_ITEMS)
end

function Gravestone.fee(): number?
	if not Gravestone.is_open() then
		return nil
	end
	local label = widget(Gravestone.GROUP, Gravestone.FEE)
	if label == nil or label.hidden or label.text == nil then
		return nil
	end
	local digits = string.match((string.gsub(label.text, "<[^>]*>", "")), "%d[%d,]*")
	return if digits then tonumber((string.gsub(digits, ",", ""))) else nil
end

local function first_option(): string?
	for _, entry in ipairs(menu() or {}) do
		if entry.option ~= "Cancel" and entry.option ~= "Walk here" then
			return entry.option
		end
	end
	return nil
end

local function left(stacks: { ItemSlot }): number
	if not Gravestone.is_open() or not Gravestone.exists() then
		return 0
	end
	local now: { [number]: number } = {}
	for _, stack in ipairs(item_container(Gravestone.CONTAINER) or {}) do
		now[stack.slot] = stack.id
	end
	local count = 0
	for _, stack in ipairs(stacks) do
		if now[stack.slot] == stack.id then
			count += 1
		end
	end
	return count
end

local function press(child: number, stacks: { ItemSlot }, what: string): boolean
	local button = widget(Gravestone.GROUP, child)
	if button == nil or button.hidden or button.action == nil then
		Log.log("Gravestone", `{what} isn't shown`)
		return false
	end
	local expected = button.action
	local discard = widget(Gravestone.GROUP, Gravestone.DISCARD)
	Mouse.move(button)
	sleep(Gravestone.SETTLE_MS)
	local seen: string? = nil
	local hovered = Widgets.wait_for(function(): boolean
		seen = first_option()
		return seen == expected
	end, Gravestone.HOVER_TIMEOUT_MS, Gravestone.POLL_MS)
	if not hovered or (discard ~= nil and discard.action == seen) then
		Log.log("Gravestone", `{what} offers "{seen or "nothing"}", not "{expected}"`)
		return false
	end
	Mouse.click()
	if
		Widgets.wait_within(function(): boolean
			return left(stacks) == 0
		end, Gravestone.TAKE_TIMEOUT_MS, Gravestone.POLL_MS)
	then
		return true
	end
	Log.log("Gravestone", `"{expected}" on {what} left {left(stacks)} of {#stacks} stacks`)
	return false
end

function Gravestone.take_free(): boolean
	local stacks = Gravestone.free_items()
	if stacks == nil then
		return false
	end
	if #stacks == 0 then
		return true
	end
	return press(Gravestone.FREE_BUTTON, stacks, "the free button")
end

function Gravestone.take_paid(max_fee: number?): boolean
	local stacks = Gravestone.paid_items()
	if stacks == nil then
		return false
	end
	if #stacks == 0 then
		return true
	end
	local cost = Gravestone.fee()
	local limit = max_fee or 0
	if cost == nil then
		Log.log("Gravestone", "the fee can't be read; not paying")
		return false
	end
	if cost > limit then
		Log.log("Gravestone", `the fee {cost} is above max_fee {limit}; not paying`)
		return false
	end
	return press(Gravestone.PAY_BUTTON, stacks, "the pay button")
end

function Gravestone.take_all(max_fee: number?): boolean
	local paid = Gravestone.paid_items()
	if paid == nil or not Gravestone.take_free() then
		return false
	end
	return #paid == 0 or Gravestone.take_paid(max_fee)
end

return Gravestone
