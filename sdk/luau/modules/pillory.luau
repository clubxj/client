--!strict
local Host = require("@volcren/host")
local sleep = Host.sleep
local time = Host.time
type Npc = Host.Npc
local ChatOptions = require("@volcren/chat_options")
local Log = require("@volcren/log")
local Npcs = require("@volcren/npcs")
local Objects = require("@volcren/objects")
local Player = require("@volcren/player")
local Random = require("@volcren/random")
local Widgets = require("@volcren/widgets")

local Pillory = {}

export type Shape = "triangle" | "diamond" | "square" | "round"

Pillory.GUARD = 380
Pillory.ACCEPT = "Okay, guv, I'll come quietly."
Pillory.CAGE = 20873
Pillory.UNLOCK = "Unlock"
Pillory.GROUP = 27
Pillory.HOLE = 3
Pillory.FIRST_KEY = 4
Pillory.FIRST_SELECT = 7
Pillory.FIRST_LOCK = 10
Pillory.LOCK_SLOTS = 6
Pillory.LOCKED = 9757
Pillory.UNLOCKED = 9758
Pillory.HOLES =
	{ [13393] = "triangle", [13394] = "diamond", [13390] = "square", [13382] = "round" } :: { [number]: Shape }
Pillory.KEYS =
	{ [11032] = "triangle", [13395] = "diamond", [4141] = "square", [13396] = "round" } :: { [number]: Shape }
Pillory.ARRIVE_TIMEOUT_MS = 10000
Pillory.OPEN_TIMEOUT_MS = 5000
Pillory.PICK_TIMEOUT_MS = 5000
Pillory.LEAVE_TIMEOUT_MS = 10000
Pillory.ATTEMPTS = 3
Pillory.POLL_MS = 100

local function model(child: number): number?
	local m = Host.widget_model(Pillory.GROUP, child)
	return if m then m.id else nil
end

function Pillory.is_open(): boolean
	return Widgets.get(Pillory.GROUP, 0) ~= nil
end

local function cage(): Host.Loc?
	local at = Player.position()
	if at == nil then
		return nil
	end
	local found = Objects.nearest(Pillory.CAGE, at)
	if found == nil or Objects.distance(found, at) > 1 then
		return nil
	end
	return found
end

function Pillory.inside(): boolean
	return Pillory.is_open() or cage() ~= nil
end

function Pillory.locks(): (number, number)
	local solved, total = 0, 0
	for i = 0, Pillory.LOCK_SLOTS - 1 do
		local id = model(Pillory.FIRST_LOCK + i)
		if id == Pillory.LOCKED then
			total += 1
		elseif id == Pillory.UNLOCKED then
			solved += 1
			total += 1
		end
	end
	return solved, total
end

function Pillory.key(): number?
	local hole_model = model(Pillory.HOLE)
	local hole = if hole_model then Pillory.HOLES[hole_model] else nil
	if hole == nil then
		Log.log("Pillory", `unknown lock hole model {hole_model}`)
		return nil
	end
	for i = 0, 2 do
		local key_model = model(Pillory.FIRST_KEY + i)
		if key_model ~= nil and Pillory.KEYS[key_model] == hole then
			return i + 1
		end
	end
	Log.log("Pillory", `no key fits the {hole} hole`)
	return nil
end

function Pillory.pick(): boolean
	local key = Pillory.key()
	if key == nil then
		return false
	end
	local solved_before = Pillory.locks()
	Random.sleep(300, 1200, "left")
	if not Widgets.click(Pillory.GROUP, Pillory.FIRST_SELECT + key - 1) then
		return false
	end
	local changed = Widgets.wait_for(function(): boolean
		return not Pillory.is_open() or Pillory.locks() ~= solved_before
	end, Pillory.PICK_TIMEOUT_MS, Pillory.POLL_MS)
	if not changed then
		Log.log("Pillory", "the key didn't count")
	end
	return changed
end

function Pillory.open(): boolean
	if Pillory.is_open() then
		return true
	end
	if ChatOptions.contains_continue() then
		ChatOptions.continue_chat()
	else
		local railing = cage()
		if railing == nil or not Objects.interact(railing, Pillory.UNLOCK) then
			return false
		end
	end
	return Widgets.wait_for(Pillory.is_open, Pillory.OPEN_TIMEOUT_MS, Pillory.POLL_MS)
end

local function leave(): boolean
	local deadline = time() + Pillory.LEAVE_TIMEOUT_MS
	while Pillory.inside() and not Pillory.is_open() and time() < deadline do
		if ChatOptions.contains_continue() then
			ChatOptions.continue_chat()
		end
		sleep(Pillory.POLL_MS)
	end
	return not Pillory.inside()
end

function Pillory.complete(): boolean
	local failures = 0
	while Pillory.inside() do
		if Pillory.is_open() then
			local solved, total = Pillory.locks()
			if Pillory.pick() then
				failures = 0
				if solved + 1 >= total then
					leave()
				end
			else
				failures += 1
			end
		elseif not Pillory.open() and not leave() then
			failures += 1
		end
		if failures >= Pillory.ATTEMPTS then
			Log.log("Pillory", "giving up on the pillory")
			return false
		end
	end
	return true
end

function Pillory.accept(guard: Npc): boolean
	if not Npcs.interact(guard, "Talk-to") then
		return false
	end
	if not ChatOptions.continue_until_option(Pillory.ACCEPT, Pillory.ARRIVE_TIMEOUT_MS) then
		Log.log("Pillory", "the guard didn't ask")
		return false
	end
	local arrived = Widgets.wait_for(function(): boolean
		if ChatOptions.contains_continue() then
			ChatOptions.continue_chat()
		end
		return Pillory.inside()
	end, Pillory.ARRIVE_TIMEOUT_MS, Pillory.POLL_MS * 5)
	if not arrived then
		Log.log("Pillory", "wasn't taken to the pillory")
		return false
	end
	return Pillory.complete()
end

return Pillory
