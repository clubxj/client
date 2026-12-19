# PuzzleBox

The sliding puzzle in clue scroll puzzle boxes (interface 306, `trail_slidepuzzle`): 24 pieces and a gap on a 5×5 grid. Clicking a piece next to the gap slides it in. Every clue tier's box is named "Puzzle box (<tier>)" and opens it with Open.

```luau
local PuzzleBox = require("@volcren/puzzle_box")
```

The pieces are read from inventory 140 (`trail_puzzleinv`), one slot per cell, row by row, with the gap as -1. The piece ids are consecutive, and the lowest id belongs in the top-left cell, so a board here holds each piece's goal cell (0 to 23) and -1 for the gap, which is solved in the bottom-right corner. The click targets are the shown children of 306:4, by cell; the gap's child is hidden.

`moves` first runs an optimal IDA* search (Manhattan distance plus linear conflicts) capped at `OPTIMAL_NODES`, which covers lightly shuffled boxes: the first box seen live was 25 moves. Past the cap it solves the board the way people do, in stages: the top row, the left column, the second row and the second column, then the last 3×3 optimally. Each stage is a weighted IDA* (`STAGE_WEIGHT`) that freezes finished lines. The last two pieces of a line are first tried directly (`STAGE_NODES`). When that fails, they are parked beside their cells and then turned in. Offline, any board takes under 0.6 s, and a fully random one takes about 200 moves.

The Monkey Madness puzzle uses the same interface with inventory 221 and ids two apart; it isn't handled.

## Constants

Definition:
```luau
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
```

Example:
```luau
print(PuzzleBox.CONTAINER)
```

## PuzzleBox.is_solvable

Definition:
```luau
function PuzzleBox.is_solvable(board: { number }): boolean
```
Whether the board can reach the solved order: an even number of inversions, which is the rule for an odd-width grid.

Example:
```luau
local board = PuzzleBox.state()
if board then
	print(PuzzleBox.is_solvable(board))
end
```

## PuzzleBox.is_solved

Definition:
```luau
function PuzzleBox.is_solved(board: { number }): boolean
```
Whether every piece is in its cell.

Example:
```luau
local board = PuzzleBox.state()
print(board ~= nil and PuzzleBox.is_solved(board))
```

## PuzzleBox.moves

Definition:
```luau
function PuzzleBox.moves(start: { number }): { number }?
```
The cells to click in order, 0 to 24 row by row, to solve `start`. Each click slides that cell's piece into the gap. Nil for a board that isn't 25 cells with one gap, or can't be solved.

Example:
```luau
local board = PuzzleBox.state()
local moves = board and PuzzleBox.moves(board)
print(moves and #moves)
```

## PuzzleBox.is_open

Definition:
```luau
function PuzzleBox.is_open(): boolean
```
Whether the puzzle interface is open.

Example:
```luau
print(PuzzleBox.is_open())
```

## PuzzleBox.open

Definition:
```luau
function PuzzleBox.open(): boolean
```
Opens the puzzle with Open on the first item in the inventory whose name starts with `ITEM`, and waits up to `OPEN_TIMEOUT_MS`. True at once when it is already open; false when no box is carried or it didn't open.

Example:
```luau
print(PuzzleBox.open())
```

## PuzzleBox.state

Definition:
```luau
function PuzzleBox.state(): { number }?
```
The open board: 25 cells row by row, each the goal cell of its piece or -1 for the gap. Nil when the puzzle is closed or the inventory doesn't hold 24 distinct consecutive pieces.

Example:
```luau
local board = PuzzleBox.state()
print(board and table.concat(board, ","))
```

## PuzzleBox.slide

Definition:
```luau
function PuzzleBox.slide(board: { number }, cell: number): { number }?
```
A copy of `board` with the piece in `cell` slid into the gap; nil when `cell` isn't next to the gap.

Example:
```luau
local board = PuzzleBox.state()
local moves = board and PuzzleBox.moves(board)
if board and moves and moves[1] then
	print(table.concat(PuzzleBox.slide(board, moves[1]) :: { number }, ","))
end
```

## PuzzleBox.move

Definition:
```luau
function PuzzleBox.move(cell: number): boolean
```
Clicks the piece in `cell` and waits up to `MOVE_TIMEOUT_MS` for the board to show it slid into the gap. False when the puzzle is closed, `cell` isn't next to the gap, or the board didn't change as expected.

Example:
```luau
local board = PuzzleBox.state()
local moves = board and PuzzleBox.moves(board)
if moves and moves[1] then
	print(PuzzleBox.move(moves[1]))
end
```

## PuzzleBox.solve

Definition:
```luau
function PuzzleBox.solve(): boolean
```
Solves the open puzzle. It pauses before the first move, then waits a short random time after each move lands, with a longer pause now and then. When a move doesn't land, it plans again from the board as it is, and gives up after `ATTEMPTS` failed moves in a row. Leaves the interface open. False when the puzzle is closed or can't be solved.

Example:
```luau
if PuzzleBox.open() then
	print(PuzzleBox.solve())
end
```
