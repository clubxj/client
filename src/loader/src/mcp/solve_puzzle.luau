--!strict
local PuzzleBox = require("@volcren/puzzle_box")
local Walker = require("@volcren/walker")

if Walker.here() == nil then
	print("The player isn't logged in.")
	return
end
if not PuzzleBox.open() then
	print("No puzzle is open and no puzzle box in the inventory opened.")
	return
end
local board = PuzzleBox.state()
if board and PuzzleBox.is_solved(board) then
	print("The puzzle is already solved.")
	return
end
local moves = board and PuzzleBox.moves(board)
if moves then
	print(`Solving the puzzle in {#moves} moves.`)
end
local ok, result = pcall(PuzzleBox.solve)
if not ok then
	print(`Couldn't solve the puzzle: {result}`)
elseif result then
	print("The puzzle is solved and still open.")
elseif not PuzzleBox.is_open() then
	print("The puzzle closed before it was solved.")
else
	print("The pieces stopped moving, so the puzzle isn't solved.")
end
