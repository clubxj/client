--!strict
local Host = require("@volcren/host")

local BLOCK = 512
local SAME_BANK = 12
local MAP = { x1 = 0, y1 = 0, x2 = 6655, y2 = 13823 }

type Found = { x: number, y: number, plane: number, name: string, id: number? }

local function is_bank(actions: { string }): boolean
	local has: { [string]: boolean } = {}
	for _, action in ipairs(actions) do
		has[action] = true
	end
	return has.Bank == true or (has.Use == true and has.Collect == true)
end

local function each_block(visit: (area: Host.Corners) -> ())
	for x = MAP.x1, MAP.x2, BLOCK do
		for y = MAP.y1, MAP.y2, BLOCK do
			visit({ x1 = x, y1 = y, x2 = x + BLOCK - 1, y2 = y + BLOCK - 1 })
		end
	end
end

local found: { Found } = {}
each_block(function(area: Host.Corners)
	for _, loc in ipairs(Host.cache_locs(area, { actions = { "Bank", "Collect" } }) or {}) do
		if is_bank(loc.actions) then
			table.insert(found, { x = loc.x, y = loc.y, plane = loc.plane, name = loc.name })
		end
	end
end)

local nameless: { number } = {}
local listed: { [number]: boolean } = {}
each_block(function(area: Host.Corners)
	for _, loc in ipairs(Host.cache_locs(area, { names = { "" } }) or {}) do
		if loc.name == "" and not listed[loc.id] then
			listed[loc.id] = true
			table.insert(nameless, loc.id)
		end
	end
end)
local shown_banks: { [number]: string } = {}
for i, view in ipairs(Host.loc_shown(nameless) or {}) do
	if is_bank(view.actions) then
		shown_banks[nameless[i]] = view.name
	end
end
each_block(function(area: Host.Corners)
	for _, loc in ipairs(Host.cache_locs(area, { names = { "" } }) or {}) do
		local name = shown_banks[loc.id]
		if loc.name == "" and name then
			table.insert(found, { x = loc.x, y = loc.y, plane = loc.plane, name = name, id = loc.id })
		end
	end
end)

local banks: { { Found } } = {}
for _, f in ipairs(found) do
	local joined = false
	for _, bank in ipairs(banks) do
		for _, other in ipairs(bank) do
			if other.plane == f.plane and math.max(math.abs(other.x - f.x), math.abs(other.y - f.y)) <= SAME_BANK then
				table.insert(bank, f)
				joined = true
				break
			end
		end
		if joined then
			break
		end
	end
	if not joined then
		table.insert(banks, { f })
	end
end

local function better(f: Found, pick: Found): boolean
	if (f.id == nil) ~= (pick.id == nil) then
		return f.id == nil
	end
	return pick.name == "" and f.name ~= ""
end

local lines = { "--!strict", "return {" }
for _, bank in ipairs(banks) do
	local pick = bank[1]
	for _, f in ipairs(bank) do
		if better(f, pick) then
			pick = f
		end
	end
	local name = string.gsub(pick.name, "<[^>]*>", "")
	local id = if pick.id then string.format(", id = %d", pick.id) else ""
	table.insert(
		lines,
		string.format("\t{ x = %d, y = %d, plane = %d, name = %q%s },", pick.x, pick.y, pick.plane, name, id)
	)
end
table.insert(lines, "}")
print(table.concat(lines, "\n"))
