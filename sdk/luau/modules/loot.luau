--!strict
local Host = require("@volcren/host")

local Loot = {}

function Loot.add(id: number, quantity: number?)
	Host.loot_banked(id, quantity or 1)
end

function Loot.remove(id: number, quantity: number?)
	Host.loot_banked(id, -(quantity or 1))
end

return Loot
