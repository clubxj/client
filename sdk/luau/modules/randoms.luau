--!strict
local Host = require("@volcren/host")
local time = Host.time
type Npc = Host.Npc
local Biometrics = require("@volcren/biometrics")
local Certer = require("@volcren/certer")
local ChatOptions = require("@volcren/chat_options")
local Inventory = require("@volcren/inventory")
local Lamp = require("@volcren/lamp")
local Log = require("@volcren/log")
local Npcs = require("@volcren/npcs")
local Pillory = require("@volcren/pillory")
local Pinball = require("@volcren/pinball")
local Stats = require("@volcren/stats")
local SurpriseExam = require("@volcren/surprise_exam")
local Widgets = require("@volcren/widgets")

local Randoms = {}

export type Handler = (npc: Npc) -> boolean

Randoms.GENIE = 326
Randoms.GENIE_LAMP = 2528
Randoms.REWARDS = { Randoms.GENIE_LAMP, "Book of Knowledge" } :: { number | string }
Randoms.GENIE_OPTION = "Talk-to"
Randoms.NILES = 5436
Randoms.MILES = 5437
Randoms.GILES = 5438
Randoms.COUNT_CHECK = 12551
Randoms.COUNT_CHECK_UNDERWATER = 12552
Randoms.DRUNKEN_DWARF = 322
Randoms.DISMISS_OPTION = "Dismiss"
Randoms.DISMISS_CHANCE = 0.7
Randoms.DECISION_MS = 180000
Randoms.DECISION_MIN_MS = 150000
Randoms.DECISION_MAX_MS = 240000
Randoms.GENIE_TIMEOUT_MS = 8000
Randoms.GENIE_SETTLE_MS = 600
Randoms.POLL_MS = 100
Randoms.LAMP_WAIT_MS = 3000
Randoms.LAMP_ATTEMPTS = 3
Randoms.LAMP_RETRY_MS = 200

local function own_index(): number?
	local name = Host.game_state().player_name
	if name == nil then
		return nil
	end
	for _, p in ipairs(Host.players() or {}) do
		if p.name == name then
			return p.index
		end
	end
	return nil
end

local function lamps_held(): number
	local count = 0
	for _, item in ipairs(Host.item_container(Lamp.INVENTORY) or {}) do
		if item.id == Randoms.GENIE_LAMP then
			count += item.quantity
		end
	end
	return count
end

function Randoms.lamp_skill(): Stats.SkillName?
	local skill, why = Host.lamp_skill()
	if why ~= nil then
		Log.log("Randoms", `can't read the lamp skill: {why}`)
	end
	if skill == nil then
		return nil
	end
	if (Stats.Skill :: any)[skill] == nil then
		Log.log("Randoms", `unknown lamp skill "{skill}"`)
		return nil
	end
	return skill :: any
end

local function held_at(slot: number): number?
	for _, item in ipairs(Host.item_container(Lamp.INVENTORY) or {}) do
		if item.slot == slot then
			return item.id
		end
	end
	return nil
end

function Randoms.use_lamps(): boolean
	Widgets.wait_for(function(): boolean
		return Lamp.slot() ~= nil
	end, Randoms.LAMP_WAIT_MS, Randoms.POLL_MS)
	local skill: Stats.SkillName? = nil
	local failures = 0
	while true do
		local slot = Lamp.slot()
		if slot == nil then
			return true
		end
		skill = skill or Randoms.lamp_skill()
		if skill == nil then
			Log.log("Randoms", "no lamp skill set for this account: keeping the lamp")
			return false
		end
		local id = held_at(slot)
		local ok, why = Lamp.use(skill :: Stats.SkillName)
		if
			ok
			and Widgets.wait_for(function(): boolean
				return held_at(slot) ~= id
			end, Randoms.LAMP_WAIT_MS, Randoms.POLL_MS)
		then
			Log.log("Randoms", `spent a lamp on {skill}`)
			failures = 0
		else
			failures += 1
			Log.log("Randoms", `couldn't spend the lamp on {skill}: {why or "it is still held"}`)
			if failures >= Randoms.LAMP_ATTEMPTS then
				return false
			end
			Host.sleep(Randoms.LAMP_RETRY_MS)
		end
	end
end

local function talk_for_lamp(npc: Npc): boolean
	local before = lamps_held()
	if not Npcs.interact(npc, Randoms.GENIE_OPTION) then
		return false
	end
	local deadline = time() + Randoms.GENIE_TIMEOUT_MS
	local got_at: number? = nil
	while time() < deadline do
		if ChatOptions.contains_continue() then
			ChatOptions.continue_chat()
		elseif lamps_held() > before then
			got_at = got_at or time()
			if time() - (got_at :: number) >= Randoms.GENIE_SETTLE_MS then
				break
			end
		end
		Host.sleep(Randoms.POLL_MS)
	end
	if got_at == nil then
		Log.log("Randoms", `{npc.name} gave no lamp`)
		return false
	end
	return true
end

local function handle_certer(npc: Npc): boolean
	local opened, closed_why = Certer.open(npc)
	if not opened then
		Log.log("Randoms", closed_why or "the quiz didn't open")
		return false
	end
	local ok, why = Certer.solve()
	if not ok then
		Log.log("Randoms", why or "the quiz wasn't answered")
	end
	return ok
end

type Decision = { dismiss: boolean, until_ms: number }

local decisions: { [number]: Decision } = {}

local function current_decision(id: number): Decision?
	local decision = decisions[id]
	if decision ~= nil and time() < decision.until_ms then
		return decision
	end
	return nil
end

local function ignoring(id: number): boolean
	local decision = current_decision(id)
	return decision ~= nil and not decision.dismiss
end

local function dismiss_or_ignore(npc: Npc): boolean
	local decision = current_decision(npc.id)
	if decision == nil then
		local held_ms =
			Biometrics.random_mode_integer(Randoms.DECISION_MS, Randoms.DECISION_MIN_MS, Randoms.DECISION_MAX_MS)
		decision = { dismiss = Biometrics.random_boolean(Randoms.DISMISS_CHANCE), until_ms = time() + held_ms }
		decisions[npc.id] = decision
		Log.log(
			"Randoms",
			`{if decision.dismiss then "dismissing" else "ignoring"} {npc.name} for {math.floor(held_ms / 1000)} s`
		)
	end
	if not (decision :: Decision).dismiss then
		return true
	end
	return Npcs.interact(npc, Randoms.DISMISS_OPTION)
end

Randoms.HANDLERS = {
	[Randoms.GENIE] = talk_for_lamp,
	[Randoms.COUNT_CHECK] = talk_for_lamp,
	[Randoms.COUNT_CHECK_UNDERWATER] = talk_for_lamp,
	[SurpriseExam.DUNCE] = SurpriseExam.accept,
	[Pinball.FLIPPA] = Pinball.accept,
	[Pillory.GUARD] = Pillory.accept,
	[Randoms.NILES] = handle_certer,
	[Randoms.MILES] = handle_certer,
	[Randoms.GILES] = handle_certer,
	[Randoms.DRUNKEN_DWARF] = dismiss_or_ignore,
} :: { [number]: Handler }

Randoms.LAMP_EVENTS = {
	[Randoms.GENIE] = true,
	[Randoms.COUNT_CHECK] = true,
	[Randoms.COUNT_CHECK_UNDERWATER] = true,
	[SurpriseExam.DUNCE] = true,
} :: { [number]: boolean }

function Randoms.find(): Npc?
	local me: number? = nil
	for _, npc in ipairs(Host.npcs() or {}) do
		if Randoms.HANDLERS[npc.id] ~= nil and not ignoring(npc.id) then
			me = me or own_index()
			if me ~= nil and npc.interacting_player == me then
				return npc
			end
		end
	end
	return nil
end

function Randoms.handle(): boolean
	if SurpriseExam.inside() then
		Log.log("Randoms", "in the Surprise Exam's classroom")
		local done = SurpriseExam.complete()
		if done then
			Randoms.use_lamps()
		end
		return done
	end
	if Pinball.inside() then
		Log.log("Randoms", "in the pinball game")
		return Pinball.complete()
	end
	if Pillory.inside() then
		Log.log("Randoms", "locked in the pillory")
		return Pillory.complete()
	end
	local npc = Randoms.find()
	if npc == nil then
		if Inventory.contains_any(Randoms.REWARDS) then
			Log.log("Randoms", "still holding a lamp from an event")
			return Randoms.use_lamps()
		end
		return false
	end
	Log.log("Randoms", `event NPC {npc.id} ({npc.name}) is interacting with us`)
	local done = Randoms.HANDLERS[npc.id](npc)
	if done and Randoms.LAMP_EVENTS[npc.id] then
		Randoms.use_lamps()
	end
	return done
end

return Randoms
