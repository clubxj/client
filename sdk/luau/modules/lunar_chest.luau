--!strict
local Host = require("@volcren/host")
local widget = Host.widget
type Widget = Host.Widget
type ItemSlot = Host.ItemSlot
local Interact = require("@volcren/interact")
local Objects = require("@volcren/objects")
local Toplevel = require("@volcren/toplevel")
local Walker = require("@volcren/walker")
local Widgets = require("@volcren/widgets")

local LunarChest = {}

LunarChest.GROUP = 868
LunarChest.CONTAINER = 847
LunarChest.FRAME = 1
LunarChest.CLOSE_INDEX = 11
LunarChest.BANK_ALL = 20
LunarChest.CHEST = 51346
LunarChest.CLAIM_OPTION = "Claim"
LunarChest.BANK_ALL_OPTION = "Bank-all"
LunarChest.OPEN_TIMEOUT_MS = 5000
LunarChest.BANK_TIMEOUT_MS = 3000
LunarChest.POLL_MS = 50

function LunarChest.is_open(): boolean
	return Toplevel.is_open(LunarChest.GROUP)
end

function LunarChest.wait_open(timeout_ms: number?): boolean
	return Widgets.wait_for(function(): boolean
		return #(LunarChest.items() or {}) > 0
	end, timeout_ms or LunarChest.OPEN_TIMEOUT_MS, LunarChest.POLL_MS)
end

function LunarChest.open(): boolean
	if LunarChest.is_open() then
		return true
	end
	local at = Walker.position()
	local chest = if at then Objects.nearest(LunarChest.CHEST, at) else nil
	if chest == nil or not Objects.approach(chest, LunarChest.CLAIM_OPTION) then
		return false
	end
	return LunarChest.wait_open()
end

function LunarChest.items(): { ItemSlot }?
	if not LunarChest.is_open() then
		return nil
	end
	local held: { ItemSlot } = {}
	for _, slot in ipairs(Host.item_container(LunarChest.CONTAINER) or {}) do
		if slot.id > 0 then
			table.insert(held, slot)
		end
	end
	return held
end

function LunarChest.bank_all(): boolean
	local held = LunarChest.items()
	if held == nil then
		return false
	elseif #held == 0 then
		return true
	end
	local button = widget(LunarChest.GROUP, LunarChest.BANK_ALL)
	if button == nil or button.hidden or not Interact.with(button, LunarChest.BANK_ALL_OPTION, nil, false) then
		return false
	end
	return Widgets.wait_for(function(): boolean
		return #(LunarChest.items() or {}) == 0
	end, LunarChest.BANK_TIMEOUT_MS, LunarChest.POLL_MS)
end

function LunarChest.close_button(): Widget?
	return if LunarChest.is_open()
		then Widgets.shown_child(LunarChest.GROUP, LunarChest.FRAME, LunarChest.CLOSE_INDEX)
		else nil
end

function LunarChest.close(key_probability: number?): boolean
	return Toplevel.close(LunarChest.GROUP, LunarChest.close_button, key_probability)
end

return LunarChest
