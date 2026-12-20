--!strict
local Host = require("@volcren/host")
local Inventory = require("@volcren/inventory")
local Log = require("@volcren/log")
local Mouse = require("@volcren/mouse")
local Random = require("@volcren/random")
local Widgets = require("@volcren/widgets")

local LightBox = {}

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

local ALL = bit32.lshift(1, LightBox.LIGHT_COUNT) - 1

function LightBox.is_open(): boolean
	return Widgets.get(LightBox.GROUP, LightBox.LIGHTS) ~= nil
end

function LightBox.open(): boolean
	if LightBox.is_open() then
		return true
	end
	for _, item in Inventory.items() or {} do
		if item.name == LightBox.ITEM then
			return Inventory.interact_slot(item.slot, LightBox.OPEN)
				and Widgets.wait_for(LightBox.is_open, LightBox.OPEN_TIMEOUT_MS, LightBox.POLL_MS)
		end
	end
	return false
end

function LightBox.state(): number?
	if not LightBox.is_open() then
		return nil
	end
	local lights = Host.widget_children(LightBox.GROUP, LightBox.LIGHTS)
	if lights == nil or #lights ~= LightBox.LIGHT_COUNT then
		return nil
	end
	local lit = 0
	for _, light in lights do
		if light.index < 0 or light.index >= LightBox.LIGHT_COUNT then
			return nil
		end
		if light.item_id == LightBox.LIT then
			lit = bit32.bor(lit, bit32.lshift(1, light.index))
		end
	end
	return lit
end

function LightBox.is_solved(lights: number): boolean
	return lights == ALL
end

function LightBox.plan(lights: number, effects: { [number]: number }): { number }?
	local known: { number } = {}
	for button = 1, LightBox.BUTTONS do
		if effects[button] then
			table.insert(known, button)
		end
	end
	local best: number? = nil
	local fewest = math.huge
	for mask = 0, bit32.lshift(1, #known) - 1 do
		local after = lights
		local presses = 0
		for i, button in known do
			if bit32.btest(mask, bit32.lshift(1, i - 1)) then
				after = bit32.bxor(after, effects[button])
				presses += 1
			end
		end
		if after == ALL and presses < fewest then
			best, fewest = mask, presses
		end
	end
	if best == nil then
		return nil
	end
	local plan: { number } = {}
	for i, button in known do
		if bit32.btest(best, bit32.lshift(1, i - 1)) then
			table.insert(plan, button)
		end
	end
	return plan
end

function LightBox.press(button: number): (number?, number?)
	local before = LightBox.state()
	local target = Widgets.get(LightBox.GROUP, LightBox.FIRST_BUTTON + button - 1)
	if before == nil or target == nil or target.hidden then
		return nil, nil
	end
	Mouse.click(target)
	local after: number? = nil
	Widgets.wait_for(function(): boolean
		after = LightBox.state()
		return after ~= nil and after ~= before
	end, LightBox.PRESS_TIMEOUT_MS, LightBox.POLL_MS)
	if after == nil or after == before then
		return nil, nil
	end
	return after, bit32.bxor(before, after)
end

local function shuffled(list: { number }): { number }
	local copy = table.clone(list)
	for i = #copy, 2, -1 do
		local j = Random.int(1, i)
		copy[i], copy[j] = copy[j], copy[i]
	end
	return copy
end

function LightBox.solve(): boolean
	local effects: { [number]: number } = {}
	local untried: { number } = {}
	for button = 1, LightBox.BUTTONS do
		table.insert(untried, button)
	end
	untried = shuffled(untried)
	local failures = 0
	Random.sleep(400, 1500)
	while true do
		local lights = LightBox.state()
		if lights == nil then
			Log.log("LightBox", "the light box isn't open")
			return false
		end
		if LightBox.is_solved(lights) then
			return true
		end
		local plan = LightBox.plan(lights, effects)
		local presses = if plan then shuffled(plan) else { table.remove(untried, 1) }
		if presses[1] == nil then
			Log.log("LightBox", "no buttons left to try")
			return false
		end
		Log.log("LightBox", if plan then `{#presses} presses` else `trying button {presses[1]}`)
		for _, button in presses do
			local after, effect = LightBox.press(button)
			if after == nil or effect == nil then
				failures += 1
				if failures >= LightBox.ATTEMPTS then
					Log.log("LightBox", "the lights stopped changing")
					return false
				end
				if effects[button] == nil then
					table.insert(untried, 1, button)
				end
				break
			end
			failures = 0
			effects[button] = effect
			if plan then
				Random.sleep(150, 600)
			else
				Random.sleep(500, 1400)
			end
		end
	end
end

return LightBox
