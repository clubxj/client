--!strict
local Host = require("@volcren/host")
local Item = require("@volcren/item")
local ItemData = require("@volcren/item_data")

local Notify = {}

local function item_name(item: Item.Item, data: ItemData.ItemPrice?): string
	if data ~= nil then
		return data.name
	end
	if type(item) == "number" then
		return Item.name(item) or `Item {item}`
	end
	return item
end

function Notify.drop(item: Item.Item, quantity: number?, notable: boolean?)
	local amount = quantity or 1
	local data = ItemData.price_data(item)
	local price = ItemData.price(item) or 0
	Host.report_notification({
		kind = "drop",
		item = item_name(item, data),
		quantity = amount,
		value = price * amount,
		notable = notable,
	})
end

function Notify.message(text: string)
	Host.report_notification({ kind = "message", text = text })
end

return Notify
