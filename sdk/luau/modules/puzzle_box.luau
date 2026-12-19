--!strict
local Host = require("@volcren/host")
local Inventory = require("@volcren/inventory")
local Log = require("@volcren/log")
local Mouse = require("@volcren/mouse")
local Random = require("@volcren/random")
local Widgets = require("@volcren/widgets")

local PuzzleBox = {}

PuzzleBox.GROUP = 306
PuzzleBox.PIECES = 4
PuzzleBox.CONTAINER = 140
PuzzleBox.ITEM = "Puzzle box ("
PuzzleBox.OPEN = "Open"
PuzzleBox.OPEN_TIMEOUT_MS = 5000
PuzzleBox.SIZE = 5
PuzzleBox.BLANK = -1
PuzzleBox.MOVE_TIMEOUT_MS = 3000
PuzzleBox.POLL_MS = 20
PuzzleBox.ATTEMPTS = 3
PuzzleBox.OPTIMAL_NODES = 200000
PuzzleBox.STAGE_NODES = 20000
PuzzleBox.STAGE_WEIGHT = 2

local SIZE = PuzzleBox.SIZE
local CELLS = SIZE * SIZE
local BLANK = PuzzleBox.BLANK

local ROW: { number } = {}
local COL: { number } = {}
local NEIGHBOURS: { { number } } = {}
local DISTANCE: { { number } } = {}

for cell = 1, CELLS do
	ROW[cell] = (cell - 1) // SIZE
	COL[cell] = (cell - 1) % SIZE
end
for cell = 1, CELLS do
	local around: { number } = {}
	if ROW[cell] > 0 then
		table.insert(around, cell - SIZE)
	end
	if ROW[cell] < SIZE - 1 then
		table.insert(around, cell + SIZE)
	end
	if COL[cell] > 0 then
		table.insert(around, cell - 1)
	end
	if COL[cell] < SIZE - 1 then
		table.insert(around, cell + 1)
	end
	NEIGHBOURS[cell] = around
end
for from = 1, CELLS do
	local row: { number } = {}
	for cell = 1, CELLS do
		row[cell] = math.abs(ROW[cell] - ROW[from]) + math.abs(COL[cell] - COL[from])
	end
	DISTANCE[from] = row
end

local function append(path: { number }, part: { number })
	for _, cell in part do
		table.insert(path, cell)
	end
end

local count: { number } = table.create(SIZE, 0)
local line: { number } = table.create(SIZE, 0)

local function conflicts(n: number): number
	if n < 2 then
		return 0
	end
	for i = 1, n do
		count[i] = 0
	end
	for i = 1, n - 1 do
		for j = i + 1, n do
			if line[i] > line[j] then
				count[i] += 1
				count[j] += 1
			end
		end
	end
	local removed = 0
	while true do
		local worst, most = 0, 0
		for i = 1, n do
			if count[i] > most then
				worst, most = i, count[i]
			end
		end
		if worst == 0 then
			return 2 * removed
		end
		removed += 1
		count[worst] = -1
		for j = 1, n do
			if count[j] > 0 and ((j < worst and line[j] > line[worst]) or (j > worst and line[worst] > line[j])) then
				count[j] -= 1
			end
		end
	end
end

local function row_conflicts(board: { number }, row: number): number
	local n = 0
	for col = 0, SIZE - 1 do
		local piece = board[row * SIZE + col + 1]
		if piece ~= BLANK and piece // SIZE == row then
			n += 1
			line[n] = piece % SIZE
		end
	end
	return conflicts(n)
end

local function col_conflicts(board: { number }, col: number): number
	local n = 0
	for row = 0, SIZE - 1 do
		local piece = board[row * SIZE + col + 1]
		if piece ~= BLANK and piece % SIZE == col then
			n += 1
			line[n] = piece // SIZE
		end
	end
	return conflicts(n)
end

local function reach(board: { number }, blank: number, target: { [number]: number }): number
	local nearest = math.huge
	for cell = 1, CELLS do
		local piece = board[cell]
		local goal = if piece ~= BLANK then target[piece] else nil
		if goal and goal ~= cell then
			local gap = DISTANCE[blank][cell] - 1
			if gap < nearest then
				nearest = gap
			end
		end
	end
	return nearest
end

local function search(
	board: { number },
	target: { [number]: number }?,
	frozen: { [number]: boolean },
	budget: number
): { number }?
	local blank = table.find(board, BLANK) :: number
	local linear = target == nil
	local rows: { number } = table.create(SIZE, 0)
	local cols: { number } = table.create(SIZE, 0)
	local h = 0
	for cell = 1, CELLS do
		local piece = board[cell]
		local goal = if piece == BLANK then nil elseif target then target[piece] else piece + 1
		if goal then
			h += DISTANCE[goal][cell]
		end
	end
	if linear then
		for i = 0, SIZE - 1 do
			rows[i + 1] = row_conflicts(board, i)
			cols[i + 1] = col_conflicts(board, i)
			h += rows[i + 1] + cols[i + 1]
		end
	end

	local path: { number } = {}
	local next_bound = math.huge
	local nodes = 0

	local function step(g: number, bound: number, from: number): boolean
		local f = g + h
		if h > 0 and not linear then
			f = g + PuzzleBox.STAGE_WEIGHT * (h + reach(board, blank, target :: { [number]: number }))
		end
		if f > bound then
			if f < next_bound then
				next_bound = f
			end
			return false
		end
		if h == 0 then
			return true
		end
		nodes += 1
		if nodes > budget then
			return false
		end
		local empty = blank
		for _, cell in NEIGHBOURS[empty] do
			if cell ~= from and not frozen[cell] then
				local piece = board[cell]
				local before = h
				board[empty] = piece
				board[cell] = BLANK
				blank = cell
				local goal = if linear then piece + 1 else (target :: { [number]: number })[piece]
				if goal then
					h += DISTANCE[goal][empty] - DISTANCE[goal][cell]
				end
				local across = ROW[cell] == ROW[empty]
				local a, b, old_a, old_b = 0, 0, 0, 0
				if linear then
					if across then
						a, b = COL[cell] + 1, COL[empty] + 1
						old_a, old_b = cols[a], cols[b]
						cols[a] = col_conflicts(board, a - 1)
						cols[b] = col_conflicts(board, b - 1)
						h += cols[a] + cols[b] - old_a - old_b
					else
						a, b = ROW[cell] + 1, ROW[empty] + 1
						old_a, old_b = rows[a], rows[b]
						rows[a] = row_conflicts(board, a - 1)
						rows[b] = row_conflicts(board, b - 1)
						h += rows[a] + rows[b] - old_a - old_b
					end
				end
				path[g + 1] = cell - 1
				if step(g + 1, bound, empty) then
					return true
				end
				path[g + 1] = nil
				if linear then
					if across then
						cols[a], cols[b] = old_a, old_b
					else
						rows[a], rows[b] = old_a, old_b
					end
				end
				h = before
				blank = empty
				board[cell] = piece
				board[empty] = BLANK
			end
		end
		return false
	end

	local bound = if linear then h else 0
	while nodes <= budget do
		next_bound = math.huge
		if step(0, bound, 0) then
			return path
		end
		bound = next_bound
	end
	return nil
end

type Stage = { goal: { [number]: number }, setup: { { [number]: number } }?, freeze: { number }? }

local STAGES: { Stage } = {
	{ goal = { [0] = 0 } },
	{ goal = { [1] = 1 } },
	{ goal = { [2] = 2 } },
	{ goal = { [3] = 3, [4] = 4 }, setup = { { [3] = 4 }, { [4] = 9 } }, freeze = { 0, 1, 2, 3, 4 } },
	{ goal = { [5] = 5 } },
	{ goal = { [10] = 10 } },
	{ goal = { [15] = 15, [20] = 20 }, setup = { { [15] = 20 }, { [20] = 21 } }, freeze = { 5, 10, 15, 20 } },
	{ goal = { [6] = 6 } },
	{ goal = { [7] = 7 } },
	{ goal = { [8] = 8, [9] = 9 }, setup = { { [8] = 9 }, { [9] = 14 } }, freeze = { 6, 7, 8, 9 } },
	{ goal = { [11] = 11 } },
	{ goal = { [16] = 16, [21] = 21 }, setup = { { [16] = 21 }, { [21] = 22 } }, freeze = { 11, 16, 21 } },
}

local function with(target: { [number]: number }, goal: { [number]: number }): { [number]: number }
	local merged = table.clone(target)
	for piece, cell in goal do
		merged[piece] = cell + 1
	end
	return merged
end

local function staged(start: { number }): { number }
	local board = table.clone(start)
	local target: { [number]: number } = {}
	local frozen: { [number]: boolean } = {}
	local path: { number } = {}
	for _, stage in STAGES do
		local goal = with(target, stage.goal)
		local direct = search(board, goal, frozen, PuzzleBox.STAGE_NODES)
		if direct == nil then
			for _, setup in stage.setup or {} do
				target = with(target, setup)
				append(path, search(board, target, frozen, math.huge) :: { number })
			end
			direct = search(board, goal, frozen, math.huge)
		end
		append(path, direct :: { number })
		target = goal
		for _, cell in stage.freeze or {} do
			frozen[cell + 1] = true
		end
	end
	append(path, search(board, nil, frozen, math.huge) :: { number })
	return path
end

function PuzzleBox.is_solvable(board: { number }): boolean
	local inversions = 0
	for i = 1, CELLS - 1 do
		local a = board[i]
		if a ~= BLANK then
			for j = i + 1, CELLS do
				local b = board[j]
				if b ~= BLANK and a > b then
					inversions += 1
				end
			end
		end
	end
	return inversions % 2 == 0
end

function PuzzleBox.is_solved(board: { number }): boolean
	for cell = 1, CELLS - 1 do
		if board[cell] ~= cell - 1 then
			return false
		end
	end
	return true
end

local function without_reversals(start: { number }, clicks: { number }): { number }
	local blanks = { (table.find(start, BLANK) :: number) - 1 }
	local kept: { number } = {}
	for _, cell in clicks do
		if #kept > 0 and cell == blanks[#blanks - 1] then
			table.remove(kept)
			table.remove(blanks)
		else
			table.insert(kept, cell)
			table.insert(blanks, cell)
		end
	end
	return kept
end

function PuzzleBox.moves(start: { number }): { number }?
	if #start ~= CELLS or not table.find(start, BLANK) or not PuzzleBox.is_solvable(start) then
		return nil
	end
	local optimal = search(table.clone(start), nil, {}, PuzzleBox.OPTIMAL_NODES)
	return optimal or without_reversals(start, staged(start))
end

function PuzzleBox.is_open(): boolean
	return Widgets.get(PuzzleBox.GROUP, PuzzleBox.PIECES) ~= nil
end

function PuzzleBox.open(): boolean
	if PuzzleBox.is_open() then
		return true
	end
	for _, item in Inventory.items() or {} do
		local name = item.name
		if name and string.sub(name, 1, #PuzzleBox.ITEM) == PuzzleBox.ITEM then
			return Inventory.interact_slot(item.slot, PuzzleBox.OPEN)
				and Widgets.wait_for(PuzzleBox.is_open, PuzzleBox.OPEN_TIMEOUT_MS, PuzzleBox.POLL_MS)
		end
	end
	return false
end

function PuzzleBox.state(): { number }?
	if not PuzzleBox.is_open() then
		return nil
	end
	local items = Host.item_container(PuzzleBox.CONTAINER)
	if items == nil then
		return nil
	end
	local ids = table.create(CELLS, BLANK)
	local lowest = math.huge
	for _, s in items do
		if s.slot >= 0 and s.slot < CELLS and s.id ~= BLANK then
			ids[s.slot + 1] = s.id
			lowest = math.min(lowest, s.id)
		end
	end
	local seen: { [number]: boolean } = {}
	local blanks = 0
	for cell, id in ids do
		if id == BLANK then
			blanks += 1
		else
			local piece = id - lowest
			if piece >= CELLS - 1 or seen[piece] then
				return nil
			end
			seen[piece] = true
			ids[cell] = piece
		end
	end
	return if blanks == 1 then ids else nil
end

local function same(a: { number }, b: { number }): boolean
	for cell = 1, CELLS do
		if a[cell] ~= b[cell] then
			return false
		end
	end
	return true
end

function PuzzleBox.slide(board: { number }, cell: number): { number }?
	local blank = table.find(board, BLANK)
	if blank == nil or not table.find(NEIGHBOURS[blank], cell + 1) then
		return nil
	end
	local after = table.clone(board)
	after[blank] = board[cell + 1]
	after[cell + 1] = BLANK
	return after
end

function PuzzleBox.move(cell: number): boolean
	local board = PuzzleBox.state()
	if board == nil then
		return false
	end
	local expected = PuzzleBox.slide(board, cell)
	local piece = Widgets.shown_child(PuzzleBox.GROUP, PuzzleBox.PIECES, cell)
	if expected == nil or piece == nil then
		return false
	end
	Mouse.click(piece)
	return Widgets.wait_for(function(): boolean
		local now = PuzzleBox.state()
		return now ~= nil and same(now, expected)
	end, PuzzleBox.MOVE_TIMEOUT_MS, PuzzleBox.POLL_MS)
end

function PuzzleBox.solve(): boolean
	local failures = 0
	while true do
		local board = PuzzleBox.state()
		if board == nil then
			Log.log("PuzzleBox", "the puzzle isn't open")
			return false
		end
		if PuzzleBox.is_solved(board) then
			return true
		end
		local moves = PuzzleBox.moves(board)
		if moves == nil then
			Log.log("PuzzleBox", "the puzzle can't be solved")
			return false
		end
		Log.log("PuzzleBox", `{#moves} moves`)
		Random.sleep(400, 1500)
		for _, cell in moves do
			if not PuzzleBox.move(cell) then
				failures += 1
				break
			end
			failures = 0
			if Random.chance(0.03) then
				Random.sleep(600, 2500)
			else
				Random.sleep(40, 260)
			end
		end
		if failures >= PuzzleBox.ATTEMPTS then
			Log.log("PuzzleBox", "the pieces stopped moving")
			return false
		end
	end
end

return PuzzleBox
