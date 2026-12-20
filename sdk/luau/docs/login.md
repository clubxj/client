# Login

Logging in from the title screen through the lobby into the game. Reasons for failure are logged.

```luau
local Login = require("@volcren/login")
```

## Login.login

Definition:
```luau
function Login.login(): boolean
```
Clicks the current login screen's next button once: Play Now, Sign in with Steam on the welcome screen of a client that signs in through Steam, or Try again after a disconnect, error or invalid credentials. The screens Steam shows after that aren't handled. `false` when not on the login screen, its layout is unknown, or the screen has no such button.

Example:
```luau
print(Login.login())
```

## Login.sign_in

Definition:
```luau
function Login.sign_in(timeout_ms: number?): boolean
```
Logs in fully from any point, including already in game: presses `Login.login` on the login screen and play on the lobby until the game shows a gameplay root interface, so a lobby that opens late or after a loading phase is still entered, then skips the recommend survey if it shows within 2 seconds. `false` on invalid credentials or when `timeout_ms` (default 60000, covering the whole process) runs out.

Example:
```luau
if not Login.sign_in() then
	print("login failed")
end
```
