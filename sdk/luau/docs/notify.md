# Notify

Sends notifications to the user's webhook through [Host.report_notification](host.md). The user decides in the loader whether each kind is sent at all, so a script reports what it would want to tell the user and nothing more. The loader sends at most 5 a minute per run and drops the rest.

```luau
local Notify = require("@volcren/notify")
```

## Notify.drop

Definition:
```luau
function Notify.drop(item: Item.Item, quantity: number?, notable: boolean?)
```
Reports a drop of `quantity` (default 1) of `item`, an id or a name. The name and the stack's value come from [ItemData](item_data.md); an untraded item, or prices that couldn't be downloaded, count as worth 0. The user's minimum value filters drops unless `notable` is true: use it for what is rare whatever it's worth, such as a pet or a unique. A drop of an item id listed under `announcements` in the script's `manifest.json` (see [Host.settings](host.md)) can also be announced in the VOLCREN Discord, for users who turn it on; the server names and values it there, and an item given by a name the price data doesn't know has no id, so it is never announced.

Example:
```luau
local Notify = require("@volcren/notify")

Notify.drop("Dragon bones", 2)
Notify.drop("Abyssal whip", 1, true)
```

## Notify.message

Definition:
```luau
function Notify.message(text: string)
```
Sends `text` (1 to 500 characters) as a message from the script. The loader replaces the account's names with `[account]` before sending.

Example:
```luau
local Notify = require("@volcren/notify")

Notify.message("Reached the boss after 3 attempts")
```
