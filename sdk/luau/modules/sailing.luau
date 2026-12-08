--!strict
local Host = require("@volcren/host")

local Sailing = {}

Sailing.ABOARD_VARBIT = 19104
Sailing.AT_HELM_VARBIT = 19205

function Sailing.is_aboard(): boolean
	return Host.varbit(Sailing.ABOARD_VARBIT) == 1
end

function Sailing.is_navigating(): boolean
	return Host.varbit(Sailing.AT_HELM_VARBIT) == 1
end

return Sailing
