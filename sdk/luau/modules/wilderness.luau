--!strict
local Host = require("@volcren/host")
type PlayerInfo = Host.PlayerInfo
local Ferox = require("@volcren/ferox")
local Player = require("@volcren/player")
local Players = require("@volcren/players")
local Transports = require("@volcren/transports")
local Varbits = require("@volcren/varbits")

local Wilderness = {}

Wilderness.INSIDE_VARBIT = 5963
Wilderness.GROUP = 90
Wilderness.LEVEL = 50

function Wilderness.inside(): boolean
	return Varbits.get(Wilderness.INSIDE_VARBIT) == 1
end

function Wilderness.level(): number
	if not Wilderness.inside() then
		return 0
	end
	local label = Host.widget(Wilderness.GROUP, Wilderness.LEVEL)
	local shown = if label and label.text then tonumber(string.match(label.text, "Level: (%d+)")) else nil
	if shown then
		return shown
	end
	local here = Player.position()
	return if here then Transports.wilderness_level(here.x, here.y) else 0
end

function Wilderness.attackers(): { PlayerInfo }
	local found: { PlayerInfo } = {}
	local level, me = Wilderness.level(), Players.me()
	if level == 0 or me == nil then
		return found
	end
	for _, p in ipairs(Players.find() or {}) do
		local known = p.combat_level > 0 and me.combat_level > 0
		local in_range = not known or math.abs(p.combat_level - me.combat_level) <= level
		if p.index ~= me.index and in_range and not Ferox.contains(p.x, p.y) then
			table.insert(found, p)
		end
	end
	return found
end

return Wilderness
