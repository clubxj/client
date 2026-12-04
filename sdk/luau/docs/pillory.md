# Pillory

The pillory random event. The Pillory Guard (NPC 380, `macro_pillory_guard`) says "You're under arrest! I've come to lock you up." and asks; "Okay, guv, I'll come quietly." locks you in a pillory and opens its lock (interface 27, `pillory`) by itself. Each round shows a padlock with a shaped hole and three swinging keys; pick the key with the same shape. Solve every lock to be sent back to the tile the guard found you on, with a coin reward. `Randoms.handle` calls `accept` for the guard and `complete` when a script starts in the pillory.

```luau
local Pillory = require("@volcren/pillory")
```

The shapes are only in the widgets' models, read with `Host.widget_model`; no varbit carries them. The key ids and the triangle and round holes come from OsrsBot's `WidgetIndices.Pillory`; the square and diamond holes were seen live.

A wrong key closes the interface, shows "That was the wrong key." in a message box, and resets every lock while adding one more (three became four). Continuing the message reopens the lock. Escape doesn't close it, so a script that tries makes `Toplevel` give up on Escape for the rest of the run.

`inside` also counts standing next to a pillory railing (object 20873), so a run started in the pillory with the lock closed reopens it with `Unlock`. Only the Yanille pillory has been seen; the Varrock and Seers' ones, which have their own tramps, may use other railings.

## Constants

Definition:
```luau
export type Shape = "triangle" | "diamond" | "square" | "round"

Pillory.GUARD = 380
Pillory.ACCEPT = "Okay, guv, I'll come quietly."
Pillory.CAGE = 20873
Pillory.UNLOCK = "Unlock"
Pillory.GROUP = 27
Pillory.HOLE = 3
Pillory.FIRST_KEY = 4
Pillory.FIRST_SELECT = 7
Pillory.FIRST_LOCK = 10
Pillory.LOCK_SLOTS = 6
Pillory.LOCKED = 9757
Pillory.UNLOCKED = 9758
Pillory.HOLES = { [13393] = "triangle", [13394] = "diamond", [13390] = "square", [13382] = "round" }
Pillory.KEYS = { [11032] = "triangle", [13395] = "diamond", [4141] = "square", [13396] = "round" }
Pillory.ARRIVE_TIMEOUT_MS = 10000
Pillory.OPEN_TIMEOUT_MS = 5000
Pillory.PICK_TIMEOUT_MS = 5000
Pillory.LEAVE_TIMEOUT_MS = 10000
Pillory.ATTEMPTS = 3
Pillory.POLL_MS = 100
```

Example:
```luau
print(Pillory.HOLES[13390])
```

## Pillory.is_open

Definition:
```luau
function Pillory.is_open(): boolean
```
Whether the lock interface is open.

Example:
```luau
print(Pillory.is_open())
```

## Pillory.inside

Definition:
```luau
function Pillory.inside(): boolean
```
Whether you are locked in a pillory: the lock is open, or a pillory railing is within a tile.

Example:
```luau
print(Pillory.inside())
```

## Pillory.locks

Definition:
```luau
function Pillory.locks(): (number, number)
```
Locks solved and locks in all, from the lock icons; 0, 0 when the interface is closed.

Example:
```luau
local solved, total = Pillory.locks()
print(`{solved}/{total}`)
```

## Pillory.key

Definition:
```luau
function Pillory.key(): number?
```
Which key, 1 to 3 from the left, fits the hole; nil (and logged) when the hole or no key is known.

Example:
```luau
print(Pillory.key())
```

## Pillory.pick

Definition:
```luau
function Pillory.pick(): boolean
```
Clicks the key that fits and waits up to `PICK_TIMEOUT_MS` for the locks to change or the interface to close. False when no key fits or nothing happened.

Example:
```luau
if Pillory.is_open() then
	print(Pillory.pick())
end
```

## Pillory.open

Definition:
```luau
function Pillory.open(): boolean
```
Reopens the lock: continues the wrong-key message, or uses `Unlock` on the railing next to you, then waits up to `OPEN_TIMEOUT_MS`.

Example:
```luau
print(Pillory.open())
```

## Pillory.complete

Definition:
```luau
function Pillory.complete(): boolean
```
Picks keys until every lock is solved, reopening the lock after a wrong key, then waits up to `LEAVE_TIMEOUT_MS` to be sent back. Gives up after `ATTEMPTS` failures in a row.

Example:
```luau
if Pillory.inside() then
	print(Pillory.complete())
end
```

## Pillory.accept

Definition:
```luau
function Pillory.accept(guard: Host.Npc): boolean
```
Talks to the guard, says "Okay, guv, I'll come quietly.", waits up to `ARRIVE_TIMEOUT_MS` to be in the pillory and runs `complete`.

Example:
```luau
local Npcs = require("@volcren/npcs")

local guard = Npcs.find(Pillory.GUARD)
if guard and guard[1] then
	print(Pillory.accept(guard[1]))
end
```
