--!strict
local Host = require("@volcren/host")
local widget = Host.widget
local widget_children = Host.widget_children
type Widget = Host.Widget
local Interact = require("@volcren/interact")
local Magic = require("@volcren/magic")
local Minimenu = require("@volcren/minimenu")
local Mouse = require("@volcren/mouse")
local Random = require("@volcren/random")
local Toplevel = require("@volcren/toplevel")
local Widgets = require("@volcren/widgets")

local AstralContact = {}

AstralContact.SPELL = "Astral Contact"
AstralContact.GROUP = 75
AstralContact.VIEW = 3
AstralContact.LIST = 4
AstralContact.OPEN_MS = 8000
AstralContact.MENU_MS = { 250, 500 }
AstralContact.NOTCH_PIXELS = 79
AstralContact.MAX_SCROLLS = 12
AstralContact.ENTRY_INSET = 12

function AstralContact.can_cast(): boolean
	return Magic.can_cast(AstralContact.SPELL)
end

function AstralContact.is_open(): boolean
	return Toplevel.is_open(AstralContact.GROUP)
end

function AstralContact.entry(name: string): Widget?
	local kids = widget_children(AstralContact.GROUP, AstralContact.LIST) or {}
	for i = 3, #kids, 3 do
		if kids[i].text == name then
			return kids[i - 2]
		end
	end
	return nil
end

function AstralContact.scroll_to(name: string): Widget?
	local last: number? = nil
	for _ = 1, AstralContact.MAX_SCROLLS do
		local view = widget(AstralContact.GROUP, AstralContact.VIEW)
		local entry = AstralContact.entry(name)
		if view == nil or entry == nil then
			return nil
		end
		if entry.y >= view.y and entry.y + entry.height <= view.y + view.height then
			return entry
		end
		if last == entry.y then
			return nil
		end
		last = entry.y
		local down = entry.y > view.y
		local away = if down then entry.y + entry.height - (view.y + view.height) else view.y - entry.y
		Mouse.scroll(math.clamp(math.ceil(away / AstralContact.NOTCH_PIXELS), 1, 3), down, view)
		Random.sleep(150, 300)
	end
	return nil
end

function AstralContact.shortcut(options: { string }): string?
	if not Magic.hover(AstralContact.SPELL) then
		return nil
	end
	Random.sleep(AstralContact.MENU_MS[1], AstralContact.MENU_MS[2])
	for _, option in options do
		if Minimenu.has(option) then
			return option
		end
	end
	return nil
end

function AstralContact.from_list(name: string): (boolean, string?)
	if not Magic.cast(AstralContact.SPELL) then
		return false, `couldn't cast {AstralContact.SPELL}`
	end
	if not Widgets.wait_for(AstralContact.is_open, AstralContact.OPEN_MS, 100) then
		return false, "the contact list didn't open"
	end
	Random.sleep(300, 700)
	local entry = AstralContact.scroll_to(name)
	if entry == nil then
		return false, `{name} isn't in the contact list`
	end
	local inset = AstralContact.ENTRY_INSET
	local ok = Interact.with({
		x1 = entry.x + inset,
		y1 = entry.y + inset,
		x2 = entry.x + entry.width - inset,
		y2 = entry.y + entry.height - inset,
	}, `Contact {name}`, nil, false)
	return ok, if ok then nil else `couldn't pick {name}`
end

function AstralContact.contact(name: string, shortcuts: { string }?): (boolean, string?, string?)
	if not Toplevel.escape_clear() then
		return false, "an interface is in the way", nil
	end
	if not (Magic.is_open() or Magic.open()) then
		return false, "the spellbook didn't open", nil
	end
	if not AstralContact.can_cast() then
		return false, `{AstralContact.SPELL} can't be cast`, nil
	end
	local option = AstralContact.shortcut(shortcuts or { name })
	if option then
		if not Magic.interact(AstralContact.SPELL, option) then
			return false, `couldn't pick {option} on {AstralContact.SPELL}`, nil
		end
		return true, nil, option
	end
	local ok, why = AstralContact.from_list(name)
	return ok, why, if ok then `Contact {name}` else nil
end

return AstralContact
