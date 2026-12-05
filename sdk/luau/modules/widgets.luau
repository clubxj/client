--!strict
local Host = require("@volcren/host")
local widget = Host.widget
local sleep = Host.sleep
local time = Host.time
type Widget = Host.Widget
type Area = Host.Area
local Mouse = require("@volcren/mouse")
type Button = Mouse.Button
local Widgets = {}

Widgets.LAYER = 0
Widgets.RECTANGLE = 3
Widgets.TEXT = 4
Widgets.SPRITE = 5
Widgets.MODEL = 6

Widgets.CHECKBOX_SPRITE = 1215
local CHECKBOX_STATES = { "unticked", "crossed", "ticked" }

function Widgets.get(group: number, child: number): Widget?
	return widget(group, child)
end

function Widgets.shown_child(group: number, child: number, index: number): Widget?
	for _, k in ipairs(Host.widget_children(group, child) or {}) do
		if k.index == index and not k.hidden then
			return k
		end
	end
	return nil
end

function Widgets.is_open(group: number, child: number): boolean
	local w = widget(group, child)
	return w ~= nil
end

function Widgets.center(w: Area): (number, number)
	return w.x + w.width // 2, w.y + w.height // 2
end

function Widgets.contains(w: Area, x: number, y: number): boolean
	return x >= w.x and y >= w.y and x < w.x + w.width and y < w.y + w.height
end

function Widgets.click(group: number, child: number, button: Button?): boolean
	local w = widget(group, child)
	if w == nil then
		return false
	end
	Mouse.click(w, button)
	return true
end

function Widgets.click_async(group: number, child: number, button: Button?): boolean
	local w = widget(group, child)
	if w == nil then
		return false
	end
	return Mouse.click_async(w, button)
end

function Widgets.checkbox(w: Widget): string?
	if w.sprite == -1 then
		return nil
	end
	local frame = w.sprite - Widgets.CHECKBOX_SPRITE
	if frame < 0 or frame > 5 then
		return nil
	end
	return CHECKBOX_STATES[frame % 3 + 1]
end

function Widgets.wait_until(check: () -> boolean, timeout_ms: number, interval_ms: number?): boolean
	local interval = interval_ms or 50
	local waited = 0
	while true do
		if check() then
			return true
		end
		if waited >= timeout_ms then
			return false
		end
		sleep(interval)
		waited += interval
	end
end

function Widgets.wait_for(check: () -> boolean, timeout_ms: number, poll_ms: number): boolean
	local deadline = time() + timeout_ms
	while true do
		if check() then
			return true
		end
		if time() >= deadline then
			return false
		end
		sleep(poll_ms)
	end
end

function Widgets.wait_within(check: () -> boolean, timeout_ms: number, poll_ms: number): boolean
	local deadline = time() + timeout_ms
	while time() < deadline do
		if check() then
			return true
		end
		sleep(poll_ms)
	end
	return false
end

function Widgets.find_by_name<T>(list: { T }, name: string, name_of: (T) -> string?): T?
	local wanted = string.lower(name)
	local loose: T? = nil
	local loose_count = 0
	for _, item in ipairs(list) do
		local have = name_of(item)
		if have ~= nil then
			have = string.lower(have)
			if have == wanted then
				return item
			elseif string.find(have, wanted, 1, true) or string.find(wanted, have, 1, true) then
				loose = item
				loose_count += 1
			end
		end
	end
	return if loose_count == 1 then loose else nil
end

return Widgets
