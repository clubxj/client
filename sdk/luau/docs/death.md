# Death

Notices that the player died and takes back what the death left behind: the grave, a deathbank (an instance's item retrieval service) and Death's Office. Built on [Gravestone](gravestone.md), [ItemRetrieval](itemretrieval.md) and [DeathOffice](deathoffice.md).

```luau
local Death = require("@volcren/death")
```

The game keeps no reliable death tile, so `check` remembers your tile each time it is called and the script must call it between units of work. What is out there now (`pending`) comes from game state, so a script started after a death sees the grave and the deathbank too; Death's Office is known only from what this run saw.

**Nothing is paid unless asked:** `max_fee` defaults to 0 and is passed to every take, which refuses a fee above it. **`recover` never banks or drops:** it returns `"full"` when the inventory has fewer free slots than the stacks it would take, counting every stack even where a stackable would merge or worn gear would be re-equipped. It doesn't re-equip gear either: whether the game puts grave items back on is the game's setting, varbit 9776.

The order is by urgency: the grave first because its timer runs (15 minutes of logged-in time, then the items go to Death's Office); then the deathbank because any later unsafe death anywhere deletes it; then Death's Office, which keeps items until collected.

**Unverified:** none of this has run on the client. Unconfirmed until it does: varp 261 outside the retrieval interface, the remote grave areas (ported from a third-party tracker), every retriever's tile, id and option in `DEATHBANKS`, the grave NPC id ranges, and the instance mapping below.

## Usage

```luau
local Death = require("@volcren/death")
local Handoff = require("@volcren/handoff")

while not Handoff.finishing() do
	-- one unit of work
	if Death.check() then
		local ok, why = Death.recover({ max_fee = 100000 })
		if not ok then
			Handoff.blocked(`death recovery: {why}`)
			return
		end
	end
end
```

## Constants

Definition:
```luau
Death.VARP = 261
Death.NEAR = 3
Death.DEAD = "Oh dear, you are dead!"
Death.RETRIEVED = "You successfully retrieved everything from your gravestone."
Death.MOVED = "Some items have been moved to Death's Office from your gravestone."
Death.NO_WAY = "no way"
Death.RESPAWN_REGIONS: { number }
Death.SAFE_REGIONS: { number }
Death.GAUNTLET_REGIONS = { 7512, 7768, 12127 }
Death.DEATHBANKS: { Deathbank }
Death.REMOTE_GRAVES: { RemoteGrave }
```
- `VARP`: the deathbank's state, the odd value of a row's pair while locked (fee unpaid), the even one once unlocked, -1 or 0 when empty. Zulrah's unlocked value is 0, so an unlocked Zulrah deathbank reads as empty.
- `NEAR`: how close `recover` walks to a grave or retriever; graves loot from 7 tiles with line of sight.
- `RESPAWN_REGIONS`: where a death puts you: the respawn points, Death's Office (first death) and the lobbies of the Gauntlet, Theatre of Blood, Colosseum, Yama and Doom.
- `SAFE_REGIONS`: deaths that lose nothing: the house, Last Man Standing and the safe minigames. Theatre of Blood Entry Mode is safe too but can't be told apart.
- `GAUNTLET_REGIONS`: deaths that lose nothing but delete any deathbank.
- `DEATHBANKS`: one row per deathbank. Tombs of Amascut is left out until its varp values are known. A row without `tile` or `option` can't be recovered: Song of the Elves (two scouts, unknown which serves which pair), The Fremennik Exiles, A Taste of Hope, Sins of the Father, Nex and The Nightmare (the wiki gives no retrieval option or place). Tiles are the wiki's map pins, plane 0 where it gives none. Vorkath and Dragon Slayer II use the Rellekka Torfinn; Dragon Slayer II's chest for Robert the Strong isn't used. The Nightmare and Phosani's Nightmare share region 15515, which reads as The Nightmare.
- `REMOTE_GRAVES`: deaths in these boss rooms and quest fights put the grave in `grave` instead, by death `area` or `regions` (and `plane`). Rows with `quest` apply only while that quest's completion matches.

## Types

Definition:
```luau
export type Deathbank = {
	name: string,
	varp: { [number]: boolean },
	regions: { number },
	quest: { name: string, regions: { number } }?,
	npcs: { number }?,
	object: number?,
	option: string?,
	tile: NavTile?,
}
export type Area = { x: number, y: number, width: number, height: number, plane: number }
export type RemoteGrave = {
	area: Area?,
	regions: { number }?,
	plane: number?,
	quest: { name: string, complete: boolean }?,
	grave: Area,
}
export type DeathRecord = {
	tile: NavTile?,
	region: number?,
	time: number,
	safe: boolean,
	clears_deathbank: boolean,
	deathbank: Deathbank?,
	grave: NavTile?,
}
export type Pending = {
	grave: { ticks: number, tile: NavTile? }?,
	deathbank: { bank: Deathbank, locked: boolean }?,
	office: true?,
}
export type RecoverOptions = { max_fee: number?, office: boolean?, walk: Walker.WalkOptions? }
```
- `Deathbank.varp` maps each varp value to whether it means locked. `regions` are where a death goes to this deathbank; `quest.regions` count too while `quest.name` is started (Vorkath's region during Dragon Slayer II).
- `DeathRecord.tile` is your last tile before the death. In an instance it is mapped to the copied source region, which holds only when the instance copies one region whole, unrotated; otherwise `tile` is nil and the source regions are still used to tell the deathbank, the remote grave and safety. `time` is Unix seconds. `grave` is where the grave should be: the remote grave area's centre or the death tile, nil when the death was safe or went to a deathbank. When a grave was already out, the game adds to it where it lies, so the earlier grave tile is kept (a death in the Wilderness or on Entrana moves it, which isn't followed).
- `Pending.office` is `true` when this run saw a grave disappear without the retrieved-everything message, or the message that items moved to Death's Office; nil means unknown, not empty.

## Death.deathbank

Definition:
```luau
function Death.deathbank(): (Deathbank?, boolean)
```
The deathbank holding items, from `VARP`, and whether it is locked; nil for none or a value no row knows.

Example:
```luau
local bank, locked = Death.deathbank()
print(bank and bank.name, locked)
```

## Death.check

Definition:
```luau
function Death.check(): DeathRecord?
```
Returns a record once per death, by the death message or by hitpoints at 0 followed by you in a respawn region; otherwise remembers your tile and returns nil. The first call only sets the starting point, so a death before it is never reported. In the Theatre of Blood the record is made when you die, though items reach the chest only if the team wipes.

Example:
```luau
local record = Death.check()
if record and not record.safe then
	print("died at", record.region, record.deathbank and record.deathbank.name)
end
```

## Death.pending

Definition:
```luau
function Death.pending(): Pending
```
What the deaths left to recover now: the grave with its ticks left and tile when this run knows it, the deathbank and its lock, and Death's Office when known.

Example:
```luau
local left = Death.pending()
print(left.grave and left.grave.ticks, left.deathbank and left.deathbank.bank.name, left.office)
```

## Death.recover

Definition:
```luau
function Death.recover(options: RecoverOptions?): (boolean, string?)
```
Takes back the grave, then the deathbank, then Death's Office when `pending` knows of items there (skipped with `office = false`). Walks with [Walker.walk](walker.md#walkerwalk) and `walk` (its `near` and `plane` are set here) to the grave, else to its known tile; to the retriever's tile, picks its option and takes all from the retrieval interface; or enters Death's Office from the respawn point, takes all and leaves. True when nothing is left. Otherwise false and why, for [Handoff.blocked](handoff.md#handoffblocked):
- `"fee"`: a fee above `max_fee`.
- `"full"`: not enough free inventory slots.
- `"no_way"`: no way to walk there.
- `"expired"`: items are in Death's Office and `office` is false.
- `"unsupported"`: a deathbank without a known retriever, or a varp value no row knows.
- `"unknown"`: the grave's tile isn't known and it isn't loaded, or something didn't open or take.

Example:
```luau
local ok, why = Death.recover({ max_fee = 50000, office = false })
print(ok, why)
```
