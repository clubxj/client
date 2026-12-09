--!strict
local Geometry = require("@volcren/geometry")
local Host = require("@volcren/host")
local Interact = require("@volcren/interact")
local Log = require("@volcren/log")
local Minimenu = require("@volcren/minimenu")
local Mouse = require("@volcren/mouse")
local Objects = require("@volcren/objects")
local Random = require("@volcren/random")
local Toplevel = require("@volcren/toplevel")
local Widgets = require("@volcren/widgets")
type Tile = Host.Tile
type Widget = Host.Widget
export type Boat = Host.Boat

export type SailOptions = {
	arrive: number?,
	timeout_ms: number?,
}

local Sailing = {}

Sailing.ABOARD_VARBIT = 19104
Sailing.AT_HELM_VARBIT = 19205
Sailing.MODE_VARBIT = 19175
Sailing.TRIM_WINDOW_VARBIT = 19111
Sailing.SPEED_BOOST_VARBIT = 19112
Sailing.SAILING = 2
Sailing.REVERSING = 3
Sailing.HELM = "Helm"
Sailing.SAILS = "Sails"
Sailing.TRIM = "Trim"
Sailing.NAVIGATE = "Navigate"
Sailing.SET_HEADING = "Set heading"
Sailing.CANCEL = "Cancel"
Sailing.SET_SAILS = "Set sails"
Sailing.UNSET_SAILS = "Un-set sails"
Sailing.STOP_BOAT = "Stop boat"
Sailing.REVERSE = "Reverse"
Sailing.RAISE_SPEED = "Raise speed"
Sailing.LOWER_SPEED = "Lower speed"
Sailing.HEADINGS = 2048
Sailing.DIRECTIONS = 16
Sailing.TILE = 128
Sailing.AIM_TILES = { 9, 7, 11, 6, 13 }
Sailing.ARRIVE = 3
Sailing.LOOKAHEAD = 6
Sailing.SHARP_TURN = 3
Sailing.SEGMENTS_AHEAD = 8
Sailing.STOP_DRIFT = 3
Sailing.STUCK_MS = 3600
Sailing.STUCK_TILES = 0.5
Sailing.LEAVE_MS = 15000
Sailing.REVERSE_MS = 2400
Sailing.SAIL_TIMEOUT_MS = 600000
Sailing.WAIT_MS = 2400
Sailing.POLL_MS = 120
Sailing.ATTEMPTS = 3
Sailing.TRIM_REACTION_MS = { 300, 1800 }

local function sidepanel(): any
	return (require :: any)("@volcren/sailing_sidepanel")
end

local function wait(check: () -> boolean, timeout_ms: number?): boolean
	return Widgets.wait_for(check, timeout_ms or Sailing.WAIT_MS, Sailing.POLL_MS)
end

function Sailing.is_aboard(): boolean
	return Host.varbit(Sailing.ABOARD_VARBIT) == 1
end

function Sailing.is_navigating(): boolean
	return Host.varbit(Sailing.AT_HELM_VARBIT) == 1
end

function Sailing.mode(): number?
	return (Host.varbit(Sailing.MODE_VARBIT))
end

function Sailing.is_under_way(): boolean
	local mode = Sailing.mode()
	return mode == Sailing.SAILING or mode == Sailing.REVERSING
end

function Sailing.boat(): Boat?
	if not Sailing.is_aboard() then
		return nil
	end
	return (Host.boat())
end

function Sailing.position(boat: Boat): (number, number)
	return boat.x - boat.local_x // Sailing.TILE + boat.local_x / Sailing.TILE,
		boat.y - boat.local_y // Sailing.TILE + boat.local_y / Sailing.TILE
end

function Sailing.heading_to(dx: number, dy: number): number
	local units = math.atan2(-dx, -dy) / (2 * math.pi) * Sailing.HEADINGS
	return math.round(units) % Sailing.HEADINGS
end

function Sailing.direction(heading: number): number
	return math.round(heading / (Sailing.HEADINGS / Sailing.DIRECTIONS)) % Sailing.DIRECTIONS
end

function Sailing.direction_to(boat: Boat, to: Tile): number
	local x, y = Sailing.position(boat)
	return Sailing.direction(Sailing.heading_to(to.x + 0.5 - x, to.y + 0.5 - y))
end

local function on_deck(name: string): Host.Loc?
	for _, loc in ipairs(Objects.find(name) or {}) do
		if loc.view == nil then
			return loc
		end
	end
	return nil
end

function Sailing.navigate(): boolean
	if Sailing.is_navigating() then
		return true
	end
	if not Sailing.is_aboard() then
		Log.log("Sailing", "not aboard a boat")
		return false
	end
	local helm = on_deck(Sailing.HELM)
	if helm == nil then
		Log.log("Sailing", "the boat's helm isn't found")
		return false
	end
	for _ = 1, Sailing.ATTEMPTS do
		if Objects.interact(helm, Sailing.NAVIGATE, false) and wait(Sailing.is_navigating) then
			return true
		end
	end
	Log.log("Sailing", "couldn't take the helm")
	return false
end

function Sailing.can_trim(): boolean
	return (Host.varbit(Sailing.TRIM_WINDOW_VARBIT) or 0) > 0
end

function Sailing.trim(): boolean
	if not Sailing.can_trim() then
		return false
	end
	local sails = on_deck(Sailing.SAILS)
	if sails == nil then
		Log.log("Sailing", "the boat's sails aren't found")
		return false
	end
	Random.sleep(Sailing.TRIM_REACTION_MS[1], Sailing.TRIM_REACTION_MS[2])
	if not Objects.interact(sails, Sailing.TRIM, false) then
		Log.log("Sailing", "couldn't trim the sails")
		return false
	end
	if
		not wait(function(): boolean
			return not Sailing.can_trim() or (Host.varbit(Sailing.SPEED_BOOST_VARBIT) or 0) > 0
		end)
	then
		Log.log("Sailing", "trimming didn't take")
		return false
	end
	return Sailing.navigate()
end

local function control_button(option: string): Widget?
	local panel = sidepanel()
	for _, button in ipairs(Host.widget_children(panel.GROUP, panel.CONTROLS) or {}) do
		if not button.hidden and button.action == option then
			return button
		end
	end
	return nil
end

function Sailing.can(option: string): boolean
	return control_button(option) ~= nil
end

function Sailing.control(option: string): boolean
	if not Sailing.navigate() then
		return false
	end
	local panel = sidepanel()
	if not panel.open_section("facilities") then
		return false
	end
	local button = control_button(option)
	if button == nil then
		Log.log("Sailing", `the {option} button isn't shown`)
		return false
	end
	local before = Sailing.mode()
	local id = panel.GROUP * 65536 + panel.CONTROLS
	if
		not Interact.with(button, option, function(entry: Host.MenuEntry): boolean
			return entry.id == id
		end, false)
	then
		Log.log("Sailing", `couldn't press {option}`)
		return false
	end
	if option == Sailing.RAISE_SPEED or option == Sailing.LOWER_SPEED then
		return true
	end
	if wait(function(): boolean
		return Sailing.mode() ~= before
	end) then
		return true
	end
	Log.log("Sailing", `{option} didn't change the boat's mode from {before}`)
	return false
end

local function settled(timeout_ms: number): boolean
	local last = Sailing.boat()
	local since = Host.time()
	local still = Host.time()
	while Host.time() - since < timeout_ms do
		Host.sleep(Sailing.POLL_MS * 2)
		local now = Sailing.boat()
		if now == nil or last == nil then
			return false
		end
		if now.local_x ~= last.local_x or now.local_y ~= last.local_y or now.heading ~= last.heading then
			still = Host.time()
		elseif Host.time() - still >= Sailing.POLL_MS * 6 then
			return true
		end
		last = now
	end
	return false
end

function Sailing.stop(): boolean
	if Sailing.is_under_way() then
		local option = if Sailing.can(Sailing.STOP_BOAT) then Sailing.STOP_BOAT else Sailing.UNSET_SAILS
		if not Sailing.control(option) then
			return false
		end
	end
	if settled(Sailing.WAIT_MS * 3) then
		return true
	end
	Log.log("Sailing", "the boat didn't come to rest")
	return false
end

local function sea_quad(boat: Boat, tile: Tile): Geometry.Quad?
	local base_x, base_y = boat.x - boat.local_x // Sailing.TILE, boat.y - boat.local_y // Sailing.TILE
	local x, y = (tile.x - base_x) * Sailing.TILE, (tile.y - base_y) * Sailing.TILE
	local corners = Host.project({
		{ x = x, y = y, z = 0, world_view = 0 },
		{ x = x, y = y + Sailing.TILE, z = 0, world_view = 0 },
		{ x = x + Sailing.TILE, y = y + Sailing.TILE, z = 0, world_view = 0 },
		{ x = x + Sailing.TILE, y = y, z = 0, world_view = 0 },
	})
	if corners == nil or #corners < 4 then
		return nil
	end
	local points = {}
	for i, p in ipairs(corners) do
		points[i] = Geometry.Point.new(math.round(p.x), math.round(p.y))
	end
	local quad = Geometry.Quad.new(points[1], points[2], points[3], points[4])
	local view, blockers = Toplevel.viewport(), Toplevel.blockers()
	for _, c in ipairs(Geometry.Quad.corners(quad)) do
		if not Toplevel.is_visible(c, view, blockers) then
			return nil
		end
	end
	return quad
end

local function aim_tile(boat: Boat, direction: number, tiles: number): Tile
	local x, y = Sailing.position(boat)
	local angle = direction / Sailing.DIRECTIONS * 2 * math.pi
	return { x = math.floor(x - math.sin(angle) * tiles), y = math.floor(y - math.cos(angle) * tiles) }
end

local function heading_entry(boat: Boat, direction: number): (Host.MenuEntry) -> boolean
	return function(entry: Host.MenuEntry): boolean
		return entry.option == Sailing.SET_HEADING
			and Sailing.direction_to(boat, { x = entry.x, y = entry.y }) == direction
	end
end

local function only_heading(entries: { Host.MenuEntry }): boolean
	for _, entry in ipairs(entries) do
		if entry.option ~= Sailing.SET_HEADING and entry.option ~= Sailing.CANCEL then
			return false
		end
	end
	return true
end

function Sailing.set_heading(direction: number): boolean
	if not Sailing.navigate() then
		return false
	end
	for _, tiles in ipairs(Sailing.AIM_TILES) do
		local boat = Sailing.boat()
		if boat == nil then
			return false
		end
		local quad = sea_quad(boat, aim_tile(boat, direction, tiles))
		if quad then
			Mouse.move(quad)
			local entries = Minimenu.entries() or {}
			local fits = heading_entry(Sailing.boat() or boat, direction)
			if entries[1] and fits(entries[1]) then
				local before = Minimenu.clicked()
				if only_heading(entries) then
					Mouse.click()
				elseif not Minimenu.select(Sailing.SET_HEADING, fits) then
					continue
				end
				local clicked = Minimenu.wait_click(before)
				if clicked and fits(clicked.entry) then
					return true
				end
				Log.log("Sailing", `the heading click picked {clicked and Minimenu.text(clicked.entry) or "nothing"}`)
			end
		end
	end
	Log.log("Sailing", `no sea tile on screen to set heading {direction}`)
	return false
end

function Sailing.route(to: Tile): ({ Tile }?, string?)
	local boat = Sailing.boat()
	if boat == nil then
		return nil, "not aboard a boat"
	end
	local x, y = Sailing.position(boat)
	return Host.sea_route({ x = math.floor(x), y = math.floor(y) }, to, boat.hull)
end

local function distance(boat: Boat, to: Tile): number
	local x, y = Sailing.position(boat)
	return math.sqrt((to.x + 0.5 - x) ^ 2 + (to.y + 0.5 - y) ^ 2)
end

local function leave_berth(to: Tile): boolean
	Log.log("Sailing", "reversing out to open sea")
	if not Sailing.control(Sailing.REVERSE) then
		return false
	end
	local clear = wait(function(): boolean
		return Sailing.route(to) ~= nil
	end, Sailing.LEAVE_MS)
	return Sailing.stop() and clear
end

local function back_off(): boolean
	Log.log("Sailing", "the boat is stuck; backing off")
	if not Sailing.stop() or not Sailing.control(Sailing.REVERSE) then
		return false
	end
	Host.sleep(Random.int(Sailing.REVERSE_MS, Sailing.REVERSE_MS * 3 // 2))
	return Sailing.stop()
end

type Point = { x: number, y: number }

local function pursue(line: { Point }, x: number, y: number, from: number): (number, Point)
	local best, segment, along = math.huge, from, 0
	for i = from, math.min(from + Sailing.SEGMENTS_AHEAD, #line - 1) do
		local a, b = line[i], line[i + 1]
		local dx, dy = b.x - a.x, b.y - a.y
		local length = dx * dx + dy * dy
		local t = if length == 0 then 1 else math.clamp(((x - a.x) * dx + (y - a.y) * dy) / length, 0, 1)
		local gap = (x - a.x - dx * t) ^ 2 + (y - a.y - dy * t) ^ 2
		if gap < best then
			best, segment, along = gap, i, t
		end
	end
	local left = Sailing.LOOKAHEAD
	local i, t = segment, along
	while true do
		local a, b = line[i], line[i + 1]
		local length = math.sqrt((b.x - a.x) ^ 2 + (b.y - a.y) ^ 2)
		local rest = length * (1 - t)
		if rest >= left or i + 1 >= #line then
			local f = if length == 0 then 1 else math.min(1, t + left / length)
			return segment, { x = a.x + (b.x - a.x) * f, y = a.y + (b.y - a.y) * f }
		end
		left -= rest
		i, t = i + 1, 0
	end
end

local function follow(legs: { Tile }, arrive: number, deadline: number): "arrived" | "stuck" | "failed"
	local goal = legs[#legs]
	local aimed: number? = nil
	local boat = Sailing.boat()
	if boat == nil then
		return "failed"
	end
	local mark_x, mark_y = Sailing.position(boat)
	local line: { Point } = { { x = mark_x, y = mark_y } }
	for _, leg in ipairs(legs) do
		table.insert(line, { x = leg.x + 0.5, y = leg.y + 0.5 })
	end
	local segment = 1
	local marked = Host.time()
	local turned = Host.time()
	local last_heading = boat.heading
	while Host.time() < deadline do
		boat = Sailing.boat()
		if boat == nil then
			return "failed"
		end
		if distance(boat, goal) <= arrive + Sailing.STOP_DRIFT then
			return if Sailing.stop() then "arrived" else "failed"
		end
		local x, y = Sailing.position(boat)
		local target: Point
		segment, target = pursue(line, x, y, segment)
		local want = Sailing.direction(Sailing.heading_to(target.x - x, target.y - y))
		local turn = math.abs((want - Sailing.direction(boat.heading) + 8) % 16 - 8)
		if want ~= aimed then
			if Sailing.set_heading(want) then
				aimed = want
				if turn >= Sailing.SHARP_TURN and Sailing.mode() == Sailing.SAILING and not Sailing.stop() then
					return "failed"
				end
				turned = Host.time()
			end
		elseif Sailing.mode() ~= Sailing.SAILING then
			if Sailing.direction(boat.heading) == want then
				if not Sailing.control(Sailing.SET_SAILS) then
					return "failed"
				end
				marked = Host.time()
			elseif boat.heading ~= last_heading then
				turned = Host.time()
			elseif Host.time() - turned >= Sailing.STUCK_MS then
				return "stuck"
			end
		end
		last_heading = boat.heading
		if Sailing.mode() == Sailing.SAILING and Sailing.can_trim() then
			Sailing.trim()
		end
		if math.sqrt((x - mark_x) ^ 2 + (y - mark_y) ^ 2) >= Sailing.STUCK_TILES then
			mark_x, mark_y, marked = x, y, Host.time()
		elseif Sailing.mode() == Sailing.SAILING and Host.time() - marked >= Sailing.STUCK_MS then
			return "stuck"
		end
		Random.sleep(Sailing.POLL_MS * 3, Sailing.POLL_MS * 5)
	end
	return "failed"
end

function Sailing.sail_to(to: Tile, options: SailOptions?): boolean
	local arrive = options and options.arrive or Sailing.ARRIVE
	local deadline = Host.time() + (options and options.timeout_ms or Sailing.SAIL_TIMEOUT_MS)
	if not Sailing.navigate() then
		return false
	end
	local legs, why = Sailing.route(to)
	if legs == nil and not Sailing.is_under_way() and leave_berth(to) then
		legs, why = Sailing.route(to)
	end
	for _ = 0, Sailing.ATTEMPTS do
		if legs == nil then
			Log.log("Sailing", `no sea route to {to.x},{to.y}: {why}`)
			Sailing.stop()
			return false
		end
		if #legs == 0 then
			return Sailing.stop()
		end
		local result = follow(legs, arrive, deadline)
		if result == "arrived" then
			return true
		end
		if result == "failed" or not back_off() then
			break
		end
		legs, why = Sailing.route(to)
	end
	Log.log("Sailing", `didn't reach {to.x},{to.y}`)
	Sailing.stop()
	return false
end

return Sailing
