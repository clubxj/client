--!strict
local Host = require("@volcren/host")
local menu = Host.menu
local widget = Host.widget
local widget_children = Host.widget_children
local item_container = Host.item_container
local sleep = Host.sleep
local time = Host.time
type Widget = Host.Widget
type ItemSlot = Host.ItemSlot
local Chat = require("@volcren/chat")
local Item = require("@volcren/item")
local ItemData = require("@volcren/item_data")
local Log = require("@volcren/log")
local Mouse = require("@volcren/mouse")
local Npcs = require("@volcren/npcs")
local Objects = require("@volcren/objects")
local Player = require("@volcren/player")
local Toplevel = require("@volcren/toplevel")
local Varbits = require("@volcren/varbits")
local Walker = require("@volcren/walker")
local Widgets = require("@volcren/widgets")

export type Entrance = {
	ids: { number },
	respawn: { x: number, y: number, plane: number },
	varbit: number?,
}

export type Quantity = number | "all"

local DeathOffice = {}

DeathOffice.GROUP = 669
DeathOffice.CONTAINER = 636
DeathOffice.REGION = 12633
DeathOffice.CAPACITY = 120
DeathOffice.FRAME = 1
DeathOffice.ITEMS = 3
DeathOffice.ONE = 6
DeathOffice.FIVE = 7
DeathOffice.X = 8
DeathOffice.ALL = 9
DeathOffice.TAKE_ALL = 10
DeathOffice.INFO = 11
DeathOffice.FREE_BELOW = 100000
DeathOffice.FEE_RATE = 0.05

DeathOffice.DEATH = 9855
DeathOffice.PORTAL = 39549
DeathOffice.COLLECT_OPTION = "Collect"
DeathOffice.ENTER_OPTION = "Enter"
DeathOffice.PORTAL_OPTION = "Use"
DeathOffice.TAKE_PREFIX = "Take"
DeathOffice.CLOSE_OPTION = "Close"
DeathOffice.AMOUNT_QUERY = "Enter amount"

DeathOffice.ENTRANCES = {
	Lumbridge = { ids = { 38426 }, respawn = { x = 3221, y = 3218, plane = 0 } },
	Falador = { ids = { 39548 }, respawn = { x = 2964, y = 3378, plane = 0 }, varbit = 668 },
	Camelot = { ids = { 39546 }, respawn = { x = 2757, y = 3479, plane = 0 }, varbit = 3910 },
	Edgeville = { ids = { 39547 }, respawn = { x = 3095, y = 3469, plane = 0 }, varbit = 621 },
	["Ferox Enclave"] = { ids = { 39637 }, respawn = { x = 3151, y = 3636, plane = 0 }, varbit = 10528 },
	Kourend = { ids = { 42344, 42345 }, respawn = { x = 1630, y = 3674, plane = 0 }, varbit = 12310 },
	["Civitas illa Fortis"] = { ids = { 52570 }, respawn = { x = 1682, y = 3135, plane = 0 }, varbit = 9805 },
	Prifddinas = { ids = { 39535 }, respawn = { x = 3265, y = 6077, plane = 0 } },
} :: { [string]: Entrance }
DeathOffice.DEFAULT_RESPAWN = "Lumbridge"

DeathOffice.OPEN_TIMEOUT_MS = 3000
DeathOffice.ENTER_TIMEOUT_MS = 10000
DeathOffice.LEAVE_TIMEOUT_MS = 10000
DeathOffice.HOVER_TIMEOUT_MS = 800
DeathOffice.PROMPT_TIMEOUT_MS = 1200
DeathOffice.AMOUNT_TIMEOUT_MS = 2500
DeathOffice.TAKE_TIMEOUT_MS = 4000
DeathOffice.POLL_MS = 50
DeathOffice.SETTLE_MS = 150

local function nth_child(child: number, index: number): Widget?
	local children = widget_children(DeathOffice.GROUP, child)
	return children and children[index + 1]
end

local function shown(child: number): Widget?
	local w = widget(DeathOffice.GROUP, child)
	if w == nil or w.hidden then
		return nil
	end
	return w
end

local function amount_in(text: string): number?
	local digits, after = string.match(text, "(%d[%d,]*)(.?)")
	if digits == nil or after == "%" or after == "k" or after == "K" then
		return nil
	end
	return tonumber((string.gsub(digits, ",", "")))
end

local function pays(option: string): boolean
	local lower = string.lower(option)
	return string.find(lower, "pay", 1, true) ~= nil or string.find(lower, "unlock", 1, true) ~= nil
end

function DeathOffice.respawn(): string?
	local unknown = false
	for name, entrance in DeathOffice.ENTRANCES do
		if entrance.varbit ~= nil then
			local value = Varbits.get(entrance.varbit)
			if value == 1 then
				return name
			elseif value == nil then
				unknown = true
			end
		end
	end
	return if unknown then nil else DeathOffice.DEFAULT_RESPAWN
end

function DeathOffice.inside(): boolean
	local pos = Player.position()
	return pos ~= nil and pos:chunk():id() == DeathOffice.REGION
end

local function wait_inside(inside: boolean, timeout_ms: number): boolean
	return Widgets.wait_for(function(): boolean
		return DeathOffice.inside() == inside
	end, timeout_ms, DeathOffice.POLL_MS)
end

local function nearest(ids: { number }): Host.Loc?
	local from = Player.position()
	if from == nil then
		return nil
	end
	local best: Host.Loc? = nil
	local best_distance = math.huge
	for _, id in ids do
		local loc = Objects.nearest(id, from)
		if loc ~= nil then
			local distance = Objects.distance(loc, from)
			if distance < best_distance then
				best, best_distance = loc, distance
			end
		end
	end
	return best
end

function DeathOffice.enter(walk_options: Walker.WalkOptions?): boolean
	if DeathOffice.inside() then
		return true
	end
	local name = DeathOffice.respawn()
	if name == nil then
		Log.log("DeathOffice", "the respawn point can't be read")
		return false
	end
	local entrance = DeathOffice.ENTRANCES[name]
	local options: Walker.WalkOptions = if walk_options then table.clone(walk_options) else {}
	options.plane = options.plane or entrance.respawn.plane
	if not Walker.walk(entrance.respawn, options) then
		Log.log("DeathOffice", `couldn't walk to the {name} respawn point`)
		return false
	end
	local loc = nearest(entrance.ids)
	if loc == nil then
		Log.log("DeathOffice", `no entrance to Death's Domain near the {name} respawn point`)
		return false
	end
	if not Objects.approach(loc, DeathOffice.ENTER_OPTION) then
		Log.log("DeathOffice", `couldn't pick {DeathOffice.ENTER_OPTION} on the {name} entrance`)
		return false
	end
	if wait_inside(true, DeathOffice.ENTER_TIMEOUT_MS) then
		return true
	end
	Log.log("DeathOffice", `{DeathOffice.ENTER_OPTION} at {name} didn't reach Death's Office`)
	return false
end

function DeathOffice.is_open(): boolean
	return Toplevel.is_open(DeathOffice.GROUP)
end

function DeathOffice.wait_open(timeout_ms: number?): boolean
	return Widgets.wait_for(DeathOffice.is_open, timeout_ms or DeathOffice.OPEN_TIMEOUT_MS, DeathOffice.POLL_MS)
end

function DeathOffice.open(): boolean
	if DeathOffice.is_open() then
		return true
	end
	local from = Player.position()
	local death = if from then Npcs.nearest(DeathOffice.DEATH, from) else nil
	if death == nil then
		Log.log("DeathOffice", "Death isn't in sight")
		return false
	end
	if not Npcs.interact(death, DeathOffice.COLLECT_OPTION) then
		Log.log("DeathOffice", `couldn't pick {DeathOffice.COLLECT_OPTION} on Death`)
		return false
	end
	if DeathOffice.wait_open() then
		return true
	end
	Log.log("DeathOffice", `{DeathOffice.COLLECT_OPTION} on Death opened nothing`)
	return false
end

function DeathOffice.items(): { ItemSlot }?
	if not DeathOffice.is_open() then
		return nil
	end
	local kept: { ItemSlot } = {}
	for _, slot in ipairs(item_container(DeathOffice.CONTAINER) or {}) do
		if slot.id > 0 then
			table.insert(kept, slot)
		end
	end
	table.sort(kept, function(a: ItemSlot, b: ItemSlot): boolean
		return a.slot < b.slot
	end)
	return kept
end

local function texts(child: number): { string }
	local found: { string } = {}
	local w = widget(DeathOffice.GROUP, child)
	if w ~= nil and w.text ~= nil then
		table.insert(found, w.text)
	end
	for _, k in ipairs(widget_children(DeathOffice.GROUP, child) or {}) do
		if k.text ~= nil then
			table.insert(found, k.text)
		end
	end
	return found
end

function DeathOffice.fee(): number?
	if not DeathOffice.is_open() then
		return nil
	end
	for _, child in { DeathOffice.INFO, DeathOffice.TAKE_ALL } do
		for _, text in texts(child) do
			local lower = string.lower((string.gsub(text, "<[^>]*>", "")))
			local tail = string.match(lower, "fee(.*)") or string.match(lower, "cost(.*)")
			local fee = if tail then amount_in(tail) else nil
			if fee ~= nil then
				return fee
			end
		end
	end
	return nil
end

function DeathOffice.cell(slot: number): Widget?
	if not DeathOffice.is_open() then
		return nil
	end
	local cell = nth_child(DeathOffice.ITEMS, slot)
	if cell == nil or cell.hidden then
		return nil
	end
	return cell
end

local function stored(item: Item.Item | { Item.Item }): ItemSlot?
	local matcher = Item.matcher(item)
	local kept = DeathOffice.items() or {}
	local ids: { number } = {}
	for _, k in kept do
		table.insert(ids, k.id)
	end
	local names = if Item.needs_names(matcher) then Item.names(ids) else nil
	for i, k in kept do
		if Item.matches(matcher, k.id, names and names[i]) then
			return k
		end
	end
	return nil
end

function DeathOffice.slot(item: Item.Item | { Item.Item }): number?
	local found = stored(item)
	return found and found.slot
end

local function held(id: number): number?
	local kept = DeathOffice.items()
	if kept == nil then
		return nil
	end
	local total = 0
	for _, k in kept do
		if k.id == id then
			total += k.quantity
		end
	end
	return total
end

local function count(): number?
	local kept = DeathOffice.items()
	return if kept then #kept else nil
end

local function charge(stacks: { ItemSlot }): number?
	local shown_fee = DeathOffice.fee()
	if shown_fee ~= nil then
		return shown_fee
	end
	local ids: { Item.Item } = {}
	for _, stack in stacks do
		table.insert(ids, stack.id)
	end
	local prices = ItemData.prices(ids)
	if prices == nil then
		return nil
	end
	local total = 0
	for i, stack in stacks do
		local price = prices[i]
		if price == nil then
			return nil
		end
		if price >= DeathOffice.FREE_BELOW then
			total += math.ceil(price * stack.quantity * DeathOffice.FEE_RATE)
		end
	end
	return total
end

local function affordable(stacks: { ItemSlot }, max_fee: number?, what: string): boolean
	local limit = max_fee or 0
	local cost = charge(stacks)
	if cost == nil then
		Log.log("DeathOffice", `{what}: the fee can't be read or estimated; not paying`)
		return false
	end
	if cost > limit then
		Log.log("DeathOffice", `{what}: the fee {cost} is above max_fee {limit}`)
		return false
	end
	return true
end

local function first_option(): string?
	local deadline = time() + DeathOffice.HOVER_TIMEOUT_MS
	while true do
		for _, entry in ipairs(menu() or {}) do
			if entry.option ~= "Cancel" and entry.option ~= "Walk here" then
				return entry.option
			end
		end
		if time() >= deadline then
			return nil
		end
		sleep(DeathOffice.POLL_MS)
	end
end

local function hover(target: Widget): string?
	Mouse.move(target)
	sleep(DeathOffice.SETTLE_MS)
	return first_option()
end

local function is_take(option: string?, amount: number?): boolean
	if option == nil or pays(option) then
		return false
	end
	if string.sub(option, 1, #DeathOffice.TAKE_PREFIX) ~= DeathOffice.TAKE_PREFIX then
		return false
	end
	local shown_amount = amount_in(option)
	return shown_amount == nil or shown_amount == amount
end

local function answer_amount(amount: number): boolean
	if Chat.answer_query(DeathOffice.AMOUNT_QUERY, tostring(amount), DeathOffice.AMOUNT_TIMEOUT_MS) then
		return true
	end
	Log.log("DeathOffice", `couldn't type {amount} for {DeathOffice.AMOUNT_QUERY}`)
	return false
end

local function select_quantity(child: number, amount: number?): (boolean, boolean)
	local button = shown(child)
	if button == nil then
		Log.log("DeathOffice", `quantity button {DeathOffice.GROUP}:{child} isn't shown`)
		return false, false
	end
	local option = hover(button)
	if option == nil or pays(option) then
		Log.log("DeathOffice", `quantity button {DeathOffice.GROUP}:{child} offers "{option or "nothing"}"`)
		return false, false
	end
	Mouse.click()
	if child ~= DeathOffice.X or amount == nil then
		return true, false
	end
	local asked = Widgets.wait_within(function(): boolean
		return Chat.find_query(DeathOffice.AMOUNT_QUERY)
	end, DeathOffice.PROMPT_TIMEOUT_MS, DeathOffice.POLL_MS)
	if asked then
		return answer_amount(amount), true
	end
	return true, false
end

local function quantity_button(amount: number?): number
	if amount == nil then
		return DeathOffice.ALL
	elseif amount == 1 then
		return DeathOffice.ONE
	elseif amount == 5 then
		return DeathOffice.FIVE
	end
	return DeathOffice.X
end

function DeathOffice.take(item: Item.Item | { Item.Item }, quantity: Quantity, max_fee: number?): boolean
	if quantity ~= "all" and (quantity < 1 or quantity ~= math.floor(quantity)) then
		Log.log("DeathOffice", `take: {quantity} isn't a quantity`)
		return false
	end
	local found = stored(item)
	if found == nil then
		Log.log("DeathOffice", "take: none of it is stored")
		return false
	end
	local before = held(found.id)
	if before == nil then
		return false
	end
	local amount: number? = if quantity == "all" or quantity >= before then nil else quantity
	local taking = { slot = found.slot, id = found.id, quantity = amount or before }
	if not affordable({ taking }, max_fee, "take") then
		return false
	end
	local child = quantity_button(amount)
	local selected, typed = select_quantity(child, amount)
	if not selected then
		return false
	end
	local cell = DeathOffice.cell(found.slot)
	if cell == nil then
		Log.log("DeathOffice", `take: slot {found.slot} isn't shown`)
		return false
	end
	local option = hover(cell)
	if not is_take(option, amount) then
		Log.log("DeathOffice", `take: slot {found.slot} offers "{option or "nothing"}"`)
		return false
	end
	Mouse.click()
	local function dropped(): boolean
		local now = held(found.id)
		return now == nil or now < before
	end
	if child == DeathOffice.X and not typed and amount ~= nil then
		local asked = false
		Widgets.wait_within(function(): boolean
			asked = Chat.find_query(DeathOffice.AMOUNT_QUERY)
			return asked or dropped()
		end, DeathOffice.PROMPT_TIMEOUT_MS, DeathOffice.POLL_MS)
		if asked and not answer_amount(amount) then
			return false
		end
	end
	if Widgets.wait_within(dropped, DeathOffice.TAKE_TIMEOUT_MS, DeathOffice.POLL_MS) then
		return true
	end
	Log.log("DeathOffice", `take: "{option}" on slot {found.slot} took nothing`)
	return false
end

function DeathOffice.take_all(max_fee: number?): boolean
	local limit = max_fee or 0
	local stacks = DeathOffice.items()
	if stacks == nil then
		return false
	end
	local before = #stacks
	if before == 0 then
		return true
	end
	if not affordable(stacks, max_fee, "take_all") then
		return false
	end
	local fee = DeathOffice.fee()
	local button = shown(DeathOffice.TAKE_ALL)
	if button == nil then
		return false
	end
	local option = hover(button)
	if option == nil then
		Log.log("DeathOffice", "take_all: the button offers nothing")
		return false
	end
	if pays(option) then
		local cost = amount_in(option) or fee
		if cost == nil or cost > limit then
			Log.log("DeathOffice", `take_all: refusing "{option}" with a limit of {limit}`)
			return false
		end
		Log.log("DeathOffice", `take_all: paying "{option}"`)
	elseif string.sub(option, 1, #DeathOffice.TAKE_PREFIX) ~= DeathOffice.TAKE_PREFIX then
		Log.log("DeathOffice", `take_all: the button offers "{option}"`)
		return false
	end
	Mouse.click()
	if
		Widgets.wait_within(function(): boolean
			local now = count()
			return now == nil or now < before
		end, DeathOffice.TAKE_TIMEOUT_MS, DeathOffice.POLL_MS)
	then
		return true
	end
	Log.log("DeathOffice", `take_all: "{option}" took nothing`)
	return false
end

function DeathOffice.close_button(): Widget?
	if not DeathOffice.is_open() then
		return nil
	end
	for _, child in ipairs(widget_children(DeathOffice.GROUP, DeathOffice.FRAME) or {}) do
		if child.action == DeathOffice.CLOSE_OPTION and not child.hidden then
			return child
		end
	end
	return nil
end

function DeathOffice.close(key_probability: number?): boolean
	return Toplevel.close(
		DeathOffice.GROUP,
		DeathOffice.close_button,
		if key_probability ~= nil and key_probability > 0 then key_probability else nil
	)
end

function DeathOffice.leave(): boolean
	if not DeathOffice.inside() then
		return true
	end
	if DeathOffice.is_open() and not DeathOffice.close() then
		return false
	end
	local portal = nearest({ DeathOffice.PORTAL })
	if portal == nil then
		Log.log("DeathOffice", "the exit portal isn't in sight")
		return false
	end
	if not Objects.interact(portal, DeathOffice.PORTAL_OPTION) then
		Log.log("DeathOffice", `couldn't pick {DeathOffice.PORTAL_OPTION} on the exit portal`)
		return false
	end
	if wait_inside(false, DeathOffice.LEAVE_TIMEOUT_MS) then
		return true
	end
	Log.log("DeathOffice", `{DeathOffice.PORTAL_OPTION} on the exit portal didn't leave Death's Office`)
	return false
end

return DeathOffice
