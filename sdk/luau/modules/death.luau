--!strict
local Host = require("@volcren/host")
type NavTile = Host.NavTile
local Chat = require("@volcren/chat")
local DeathOffice = require("@volcren/deathoffice")
local Gravestone = require("@volcren/gravestone")
local Inventory = require("@volcren/inventory")
local ItemRetrieval = require("@volcren/itemretrieval")
local Npcs = require("@volcren/npcs")
local Objects = require("@volcren/objects")
local Player = require("@volcren/player")
local Quests = require("@volcren/quests")
local Varps = require("@volcren/varps")
local Walker = require("@volcren/walker")

export type Deathbank = {
	name: string,
	varp: { [number]: boolean },
	regions: { number },
	quest: { name: string, regions: { number } }?,
	npcs: { number }?,
	object: number?,
	option: string?,
	tile: NavTile?,
}

export type Area = { x: number, y: number, width: number, height: number, plane: number }

export type RemoteGrave = {
	area: Area?,
	regions: { number }?,
	plane: number?,
	quest: { name: string, complete: boolean }?,
	grave: Area,
}

export type DeathRecord = {
	tile: NavTile?,
	region: number?,
	time: number,
	safe: boolean,
	clears_deathbank: boolean,
	deathbank: Deathbank?,
	grave: NavTile?,
}

export type Pending = {
	grave: { ticks: number, tile: NavTile? }?,
	deathbank: { bank: Deathbank, locked: boolean }?,
	office: true?,
}

export type RecoverOptions = {
	max_fee: number?,
	office: boolean?,
	walk: Walker.WalkOptions?,
}

type Spot = { tile: NavTile?, regions: { number }, plane: number }

local Death = {}

Death.VARP = 261
Death.NEAR = 3
Death.DEAD = "Oh dear, you are dead!"
Death.RETRIEVED = "You successfully retrieved everything from your gravestone."
Death.MOVED = "Some items have been moved to Death's Office from your gravestone."
Death.NO_WAY = "no way"

Death.RESPAWN_REGIONS = {
	12850,
	11828,
	12342,
	11062,
	12600,
	6457,
	12894,
	13150,
	6705,
	6704,
	14642,
	12172,
	12633,
	7316,
	5789,
	5269,
}

Death.SAFE_REGIONS = {
	7534,
	7535,
	7790,
	7791,
	8046,
	8047,
	8302,
	8303,
	13658,
	13659,
	13660,
	13914,
	13915,
	13916,
	13918,
	13919,
	13920,
	14174,
	14175,
	14176,
	14430,
	14431,
	14432,
	9520,
	9620,
	8493,
	8748,
	8749,
	9005,
	10536,
	7508,
	7509,
	10322,
	9033,
	9551,
	9043,
	9552,
	15150,
	13362,
	13363,
}

Death.GAUNTLET_REGIONS = { 7512, 7768, 12127 }

Death.DEATHBANKS = {
	{
		name = "Volcanic Mine",
		varp = { [1] = true, [2] = false },
		regions = { 15262, 15263 },
		npcs = { 7776 },
		option = "Retrieve",
		tile = { x = 3817, y = 3809, plane = 0 },
	},
	{
		name = "Grotesque Guardians",
		varp = { [3] = true, [4] = false },
		regions = { 6727 },
		object = 31675,
		option = "Search",
		tile = { x = 3422, y = 3544, plane = 2 },
	},
	{
		name = "Vorkath",
		varp = { [5] = true, [6] = false },
		regions = { 9023 },
		npcs = { 10405, 10406 },
		option = "Collect",
		tile = { x = 2641, y = 3697, plane = 0 },
	},
	{
		name = "Dragon Slayer II",
		varp = { [7] = true, [8] = false },
		regions = { 6486, 6487, 6488, 6489, 6742, 6743, 6744, 6745 },
		quest = { name = "Dragon Slayer II", regions = { 9023 } },
		npcs = { 10405, 10406 },
		option = "Collect",
		tile = { x = 2641, y = 3697, plane = 0 },
	},
	{
		name = "A Taste of Hope",
		varp = { [9] = true, [10] = false },
		regions = {},
		object = 32596,
		tile = { x = 3657, y = 3223, plane = 0 },
	},
	{
		name = "Theatre of Blood",
		varp = { [11] = true, [12] = false },
		regions = { 12611, 12612, 12613, 12867, 12869, 13122, 13123, 13125, 13379 },
		object = 32656,
		option = "Claim",
		tile = { x = 3657, y = 3223, plane = 0 },
	},
	{
		name = "Alchemical Hydra",
		varp = { [13] = true, [14] = false },
		regions = { 5536 },
		npcs = { 8608 },
		option = "Collect",
		tile = { x = 1348, y = 10243, plane = 0 },
	},
	{
		name = "Hespori",
		varp = { [15] = true, [16] = false },
		regions = { 5021 },
		npcs = { 8588 },
		option = "Collect",
		tile = { x = 1231, y = 3729, plane = 0 },
	},
	{
		name = "The Mimic",
		varp = { [17] = true, [18] = false },
		regions = {},
		object = 34733,
		option = "Search",
		tile = { x = 1646, y = 3570, plane = 1 },
	},
	{
		name = "Song of the Elves",
		varp = { [19] = true, [20] = false, [21] = true, [22] = false },
		regions = {},
		npcs = { 8965, 8966 },
		option = "Collect",
	},
	{
		name = "The Fremennik Exiles",
		varp = { [23] = true, [24] = false },
		regions = {},
		npcs = { 9268 },
	},
	{
		name = "The Nightmare",
		varp = { [25] = true, [26] = false },
		regions = { 15515 },
		npcs = { 9413, 9414 },
		tile = { x = 3808, y = 9744, plane = 0 },
	},
	{
		name = "Phosani's Nightmare",
		varp = { [27] = true, [28] = false },
		regions = {},
		npcs = { 9471, 9472 },
		option = "Collect",
		tile = { x = 3810, y = 9780, plane = 0 },
	},
	{
		name = "Hallowed Sepulchre",
		varp = { [29] = true, [30] = false },
		regions = { 8797, 9051, 9052, 9053, 9054, 9309, 9563, 9565, 9821, 10074, 10075, 10077 },
		npcs = { 9639, 9640 },
		option = "Collect",
		tile = { x = 2400, y = 5986, plane = 0 },
	},
	{
		name = "Sins of the Father",
		varp = { [31] = true, [32] = false },
		regions = {},
	},
	{
		name = "Zulrah",
		varp = { [33] = true },
		regions = { 9007, 9008 },
		npcs = { 2124, 2033 },
		option = "Collect",
		tile = { x = 2212, y = 3057, plane = 0 },
	},
	{
		name = "Nex",
		varp = { [36] = true, [37] = false },
		regions = { 11601 },
	},
} :: { Deathbank }

Death.REMOTE_GRAVES = {
	{
		area = { x = 3616, y = 9797, width = 35, height = 40, plane = 0 },
		grave = { x = 3657, y = 9812, width = 5, height = 7, plane = 0 },
	},
	{ regions = { 4883, 5140, 5395 }, plane = 0, grave = { x = 1307, y = 1247, width = 7, height = 6, plane = 0 } },
	{
		area = { x = 1805, y = 3087, width = 40, height = 40, plane = 0 },
		grave = { x = 1800, y = 9504, width = 5, height = 5, plane = 0 },
	},
	{ regions = { 5269, 13668, 14180 }, plane = 0, grave = { x = 1309, y = 9549, width = 5, height = 8, plane = 0 } },
	{
		area = { x = 3028, y = 6434, width = 23, height = 24, plane = 0 },
		grave = { x = 3038, y = 6428, width = 3, height = 5, plane = 0 },
	},
	{ regions = { 8291 }, plane = 0, grave = { x = 2059, y = 6433, width = 8, height = 5, plane = 0 } },
	{
		area = { x = 1118, y = 3407, width = 23, height = 21, plane = 0 },
		grave = { x = 1113, y = 3426, width = 7, height = 8, plane = 0 },
	},
	{ regions = { 9571, 10595, 12898 }, plane = 0, grave = { x = 2921, y = 5821, width = 3, height = 6, plane = 0 } },
	{
		area = { x = 1501, y = 3273, width = 23, height = 26, plane = 0 },
		grave = { x = 1521, y = 3287, width = 10, height = 11, plane = 0 },
	},
	{
		area = { x = 2823, y = 5295, width = 21, height = 15, plane = 2 },
		grave = { x = 2834, y = 5288, width = 11, height = 7, plane = 2 },
	},
	{
		area = { x = 2863, y = 5351, width = 15, height = 21, plane = 2 },
		grave = { x = 2857, y = 5349, width = 6, height = 11, plane = 2 },
	},
	{
		area = { x = 2888, y = 5257, width = 21, height = 20, plane = 0 },
		grave = { x = 2908, y = 5261, width = 7, height = 10, plane = 0 },
	},
	{
		area = { x = 2917, y = 5317, width = 21, height = 16, plane = 2 },
		grave = { x = 2923, y = 5333, width = 7, height = 7, plane = 2 },
	},
	{
		regions = { 11330 },
		quest = { name = "Secrets of the North", complete = true },
		grave = { x = 2908, y = 10313, width = 7, height = 10, plane = 0 },
	},
	{
		regions = { 11330 },
		quest = { name = "Secrets of the North", complete = false },
		grave = { x = 2844, y = 10333, width = 5, height = 6, plane = 0 },
	},
	{
		area = { x = 2908, y = 9560, width = 7, height = 15, plane = 0 },
		grave = { x = 2949, y = 9571, width = 7, height = 7, plane = 0 },
	},
	{ regions = { 9048 }, plane = 0, grave = { x = 1658, y = 10042, width = 12, height = 12, plane = 0 } },
	{ regions = { 6045 }, plane = 0, grave = { x = 1438, y = 10074, width = 4, height = 6, plane = 0 } },
	{ regions = { 13456 }, plane = 0, grave = { x = 3411, y = 2843, width = 7, height = 10, plane = 0 } },
	{
		area = { x = 3613, y = 4578, width = 28, height = 10, plane = 0 },
		grave = { x = 3577, y = 4602, width = 5, height = 5, plane = 0 },
	},
	{
		area = { x = 2517, y = 9201, width = 33, height = 28, plane = 1 },
		grave = { x = 2531, y = 9232, width = 16, height = 9, plane = 1 },
	},
	{
		regions = { 8023 },
		plane = 0,
		quest = { name = "Monkey Madness II", complete = false },
		grave = { x = 2427, y = 3514, width = 14, height = 6, plane = 0 },
	},
	{
		regions = { 8280, 8536 },
		plane = 0,
		quest = { name = "Monkey Madness II", complete = false },
		grave = { x = 2427, y = 3514, width = 14, height = 6, plane = 0 },
	},
} :: { RemoteGrave }

local since: number? = nil
local last: Spot? = nil
local armed = false
local dying = false
local had_grave = false
local retrieved = false
local office = false
local grave_tile: NavTile? = nil

local function region_of(tile: { x: number, y: number }): number
	return (tile.x // 64) * 256 + tile.y // 64
end

local function any_in(regions: { number }, list: { number }): boolean
	for _, region in regions do
		if table.find(list, region) then
			return true
		end
	end
	return false
end

local function spot(): Spot?
	local pos = Player.position()
	if pos == nil then
		return nil
	end
	if not Player.in_instance() then
		return {
			tile = { x = pos.x, y = pos.y, plane = pos.plane },
			regions = { pos:chunk():id() },
			plane = pos.plane,
		}
	end
	local chunks = Player.instance_chunks()
	if chunks == nil then
		return nil
	end
	local regions: { number } = {}
	for _, chunk in chunks do
		table.insert(regions, chunk:id())
	end
	local tile: NavTile? = nil
	if #chunks == 1 then
		tile = { x = chunks[1].x * 64 + pos.x % 64, y = chunks[1].y * 64 + pos.y % 64, plane = pos.plane }
	end
	return { tile = tile, regions = regions, plane = pos.plane }
end

local function contains(area: Area, tile: NavTile): boolean
	return tile.plane == area.plane
		and tile.x >= area.x
		and tile.x < area.x + area.width
		and tile.y >= area.y
		and tile.y < area.y + area.height
end

local function centre(area: Area): NavTile
	return { x = area.x + area.width // 2, y = area.y + area.height // 2, plane = area.plane }
end

local function remote(at: Spot): NavTile?
	for _, row in Death.REMOTE_GRAVES do
		local quest = row.quest
		if quest == nil or Quests.is_complete(quest.name) == quest.complete then
			local area = row.area
			local regions = row.regions
			local tile = at.tile
			if area ~= nil and tile ~= nil and contains(area, tile) then
				return centre(row.grave)
			end
			if regions ~= nil and (row.plane == nil or row.plane == at.plane) and any_in(at.regions, regions) then
				return centre(row.grave)
			end
		end
	end
	return nil
end

local function bank_at(regions: { number }): Deathbank?
	for _, bank in Death.DEATHBANKS do
		local quest = bank.quest
		if quest ~= nil and any_in(regions, quest.regions) and Quests.state(quest.name) == "started" then
			return bank
		end
	end
	for _, bank in Death.DEATHBANKS do
		if any_in(regions, bank.regions) then
			return bank
		end
	end
	return nil
end

local function make_record(at: Spot?, time: number): DeathRecord
	local regions = if at then at.regions else {}
	local tile = if at then at.tile else nil
	local safe = any_in(regions, Death.SAFE_REGIONS)
	local gauntlet = any_in(regions, Death.GAUNTLET_REGIONS)
	local bank = if safe or gauntlet then nil else bank_at(regions)
	local grave = if safe or gauntlet or bank or at == nil then nil else remote(at) or tile
	return {
		tile = tile,
		region = if tile then region_of(tile) elseif #regions == 1 then regions[1] else nil,
		time = time,
		safe = safe or gauntlet,
		clears_deathbank = not safe,
		deathbank = bank,
		grave = grave,
	}
end

local function scan(): number?
	local died: number? = nil
	if since == nil then
		local newest = Chat.last_message()
		since = if newest then newest.uid else -1
	else
		for _, message in Chat.new_messages(since :: number, { Chat.MessageType.GAME }) or {} do
			since = message.uid
			if string.find(message.text, Death.DEAD, 1, true) then
				died = message.time / 1000
			elseif string.find(message.text, Death.RETRIEVED, 1, true) then
				retrieved = true
			elseif string.find(message.text, Death.MOVED, 1, true) then
				office = true
			end
		end
	end
	local grave = Gravestone.exists()
	if grave and not had_grave then
		retrieved = false
	elseif had_grave and not grave then
		if not retrieved then
			office = true
		end
		grave_tile = nil
	end
	had_grave = grave
	return died
end

function Death.deathbank(): (Deathbank?, boolean)
	local value = Varps.get(Death.VARP)
	if value == nil or value <= 0 then
		return nil, false
	end
	for _, bank in Death.DEATHBANKS do
		local locked = bank.varp[value]
		if locked ~= nil then
			return bank, locked
		end
	end
	return nil, false
end

function Death.check(): DeathRecord?
	local grave_before = had_grave
	local died = scan()
	local hp = Player.hitpoints()
	local pos = Player.position()
	if
		died == nil
		and dying
		and hp ~= nil
		and hp > 0
		and pos ~= nil
		and table.find(Death.RESPAWN_REGIONS, pos:chunk():id())
	then
		died = Host.unix_time()
	end
	if died ~= nil then
		local made = make_record(last, died)
		if made.grave ~= nil and not (grave_before and grave_tile ~= nil) then
			grave_tile = made.grave
		end
		dying = false
		armed = false
		last = nil
		return made
	end
	if hp == nil then
		return nil
	end
	if hp > 0 then
		dying = false
		armed = true
		last = spot() or last
	elseif armed then
		dying = true
		armed = false
	end
	return nil
end

function Death.pending(): Pending
	scan()
	local ticks = Gravestone.ticks_left()
	local bank, locked = Death.deathbank()
	return {
		grave = if ticks > 0 then { ticks = ticks, tile = grave_tile } else nil,
		deathbank = if bank then { bank = bank, locked = locked } else nil,
		office = if office then true else nil,
	}
end

local function guarded(action: () -> boolean): string?
	local ok, result = pcall(action)
	if not ok then
		if string.find(tostring(result), Death.NO_WAY, 1, true) then
			return "no_way"
		end
		error(result, 0)
	end
	return if result then nil else "unknown"
end

local function walk(to: NavTile, options: Walker.WalkOptions?): string?
	local go: Walker.WalkOptions = if options then table.clone(options) else {}
	go.near, go.plane = Death.NEAR, to.plane
	return guarded(function(): boolean
		return Walker.walk({ x = to.x, y = to.y }, go)
	end)
end

local function fits(stacks: number): boolean
	return (Inventory.free_slots() or 0) >= stacks
end

local function take_grave(max_fee: number, options: Walker.WalkOptions?): string?
	local here = Player.position()
	local found = Gravestone.find()
	local target: NavTile? = if found and here then { x = found.x, y = found.y, plane = here.plane } else grave_tile
	if target == nil then
		return "unknown"
	end
	if here == nil or here.plane ~= target.plane or Walker.distance(here, target) > Death.NEAR then
		local why = walk(target, options)
		if why then
			return why
		end
	end
	if not Gravestone.exists() then
		return nil
	end
	if not Gravestone.open() then
		return "unknown"
	end
	local free = Gravestone.free_items() or {}
	local paid = Gravestone.paid_items() or {}
	if not fits(#free + #paid) then
		Gravestone.close()
		return "full"
	end
	if Gravestone.take_all(max_fee) then
		if Gravestone.is_open() then
			Gravestone.close()
		end
		return nil
	end
	local fee = Gravestone.fee()
	local why = if #(Gravestone.paid_items() or {}) > 0 and (fee == nil or fee > max_fee) then "fee" else "unknown"
	Gravestone.close()
	return why
end

local function open_retriever(bank: Deathbank, option: string): boolean
	local here = Player.position()
	if here == nil then
		return false
	end
	if bank.object ~= nil then
		local loc = Objects.nearest(bank.object, here)
		return loc ~= nil and Objects.approach(loc, option)
	end
	local best: Host.Npc? = nil
	for _, id in bank.npcs or {} do
		local npc = Npcs.nearest(id, here)
		if npc ~= nil and (best == nil or Npcs.distance(npc, here) < Npcs.distance(best, here)) then
			best = npc
		end
	end
	return best ~= nil and Npcs.approach(best, option)
end

local function take_deathbank(bank: Deathbank, max_fee: number, options: Walker.WalkOptions?): string?
	local tile, option = bank.tile, bank.option
	if tile == nil or option == nil or (bank.npcs == nil and bank.object == nil) then
		return "unsupported"
	end
	local why = walk(tile, options)
	if why then
		return why
	end
	if not open_retriever(bank, option) or not ItemRetrieval.wait_open() then
		return "unknown"
	end
	if not fits(ItemRetrieval.count() or 0) then
		ItemRetrieval.close()
		return "full"
	end
	if ItemRetrieval.take_all(max_fee) then
		ItemRetrieval.close()
		return nil
	end
	local fee = ItemRetrieval.fee()
	ItemRetrieval.close()
	return if fee ~= nil and fee > max_fee then "fee" else "unknown"
end

local function take_office(max_fee: number, options: Walker.WalkOptions?): string?
	local why = guarded(function(): boolean
		return DeathOffice.enter(options)
	end)
	if why then
		return why
	end
	if not DeathOffice.open() then
		DeathOffice.leave()
		return "unknown"
	end
	local stacks = #(DeathOffice.items() or {})
	if stacks > 0 and not fits(stacks) then
		DeathOffice.leave()
		return "full"
	end
	if not DeathOffice.take_all(max_fee) then
		local fee = DeathOffice.fee()
		DeathOffice.leave()
		return if fee ~= nil and fee > max_fee then "fee" else "unknown"
	end
	local left = #(DeathOffice.items() or {})
	DeathOffice.leave()
	if left > 0 then
		return "full"
	end
	office = false
	return nil
end

function Death.recover(options: RecoverOptions?): (boolean, string?)
	local opts: RecoverOptions = options or {}
	local max_fee = opts.max_fee or 0
	scan()
	if Gravestone.exists() then
		local why = take_grave(max_fee, opts.walk)
		if why then
			return false, why
		end
	end
	scan()
	local bank = Death.deathbank()
	if bank ~= nil then
		local why = take_deathbank(bank, max_fee, opts.walk)
		if why then
			return false, why
		end
	elseif (Varps.get(Death.VARP) or -1) > 0 then
		return false, "unsupported"
	end
	scan()
	if office then
		if opts.office == false then
			return false, "expired"
		end
		local why = take_office(max_fee, opts.walk)
		if why then
			return false, why
		end
	end
	scan()
	if Gravestone.exists() or Death.deathbank() ~= nil or office then
		return false, "unknown"
	end
	return true, nil
end

return Death
