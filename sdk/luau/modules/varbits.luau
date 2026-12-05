--!strict
local Host = require("@volcren/host")
local Varbits = {}

Varbits.SPELLBOOK = 4070
Varbits.BUSY = 12393
Varbits.GRICOLLER_CAN_CHARGES = 4908

function Varbits.get(id: number): number?
	return Host.varbit(id)
end

return Varbits
