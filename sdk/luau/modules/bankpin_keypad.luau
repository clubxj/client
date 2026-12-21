--!strict

local Host = require("@volcren/host")
local Toplevel = require("@volcren/toplevel")
local Widgets = require("@volcren/widgets")

local BankpinKeypad = {
	GROUP = 213,
	TITLE = 2,
	ENTERED = table.freeze({ 3, 4, 5, 6 }),
	INSTRUCTION = 7,
	PROMPT = 10,
	EXIT = 13,
	FORGOT = 15,
	BUTTONS = table.freeze({ 16, 18, 20, 22, 24, 26, 28, 30, 32, 34 }),
	CLOSE_TIMEOUT_MS = 1800,
}

function BankpinKeypad.is_open(): boolean
	return Toplevel.is_open(BankpinKeypad.GROUP)
end

function BankpinKeypad.enter(): string
	return Host.bank_pin_enter()
end

function BankpinKeypad.close(): boolean
	if not BankpinKeypad.is_open() then
		return true
	end
	if not Widgets.click(BankpinKeypad.GROUP, BankpinKeypad.EXIT) then
		return false
	end
	return Widgets.wait_until(function(): boolean
		return not BankpinKeypad.is_open()
	end, BankpinKeypad.CLOSE_TIMEOUT_MS, 100)
end

return BankpinKeypad
