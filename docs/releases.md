# Releases, signing and the installer

## What a push to `main` does

`.github/workflows/release.yml`: `build` + `build-loader` + `sdk` -> `package` (Linux tar) + `msi` -> `sign` -> `publish` -> `release` -> `notify`. Pull requests stop before `sign`.

- Version `YYYY.MM.DD-<7-char commit>` (commit's UTC date) and build = commit Unix time, identical in every job. Manifest `build` orders releases, so an older signed manifest is never offered.
- The injector and the loader both build `sdk/luau` in ([sdk.md](sdk.md)), so a release's SDK is exactly the one in its commit.
- Rust (`RUST_VERSION`) is pinned so the build cache survives. The "Restore source mtimes" step backdates tracked files and touches only those changed since `target/.built-commit`; without it every crate rebuilds.
- The Windows loader is built on a `windows-latest` runner (MSVC target, static CRT) because GPUI compiles its HLSL shaders with `fxc.exe` only on a Windows host, so a release Windows loader can't be built on Linux. Agent and injector still cross-compile with MinGW in `build`.
- MinGW comes from cached `.deb`s keyed on the runner's OS release and `MINGW_PACKAGES`, because the Ubuntu mirror sometimes serves them slowly enough to stall the build for half an hour. Only the `-win32` variants are listed: the metapackages also pull the unused `-posix` ones.
- A failing `installer/test-msi.ps1` stops the release before signing.
- `notify` posts to the client's Discord forum post only after `release` succeeds, listing the commits since the previous release's tag, so commits whose build failed are still announced. `DISCORD_WEBHOOK_URL` is the forum webhook's URL with `?thread_id=<post id>`.

## luau-analyze

Both packages ship `luau-analyze` next to the loader for the MCP `check_luau` tool ([mcp.md](mcp.md)), since script authors don't have Luau installed. It is the official release build, pinned to the version in `sdk/luau/mise.toml` so the loader checks scripts the way the SDK's lint does. The Windows build needs the MSVC 2015+ runtime, which the MSI doesn't install.

To bump: set `LUAU_VERSION` in `release.yml` to the new tag, set `LUAU_UBUNTU_SHA256` and `LUAU_WINDOWS_SHA256` to the hashes of that tag's `luau-ubuntu.zip` and `luau-windows.zip` (`gh release download <tag> -R luau-lang/luau -p 'luau-*.zip'`, `sha256sum`, and compare with `gh release view <tag> -R luau-lang/luau --json assets`), and bump `sdk/luau/mise.toml` with it.

## Bucket layout (public `client`)

- `<version>/volcren-windows-<version>.msi`, `<version>/volcren-linux-<version>.tar.gz`; cached a year.
- `<version>/injector.exe` and `.minisig`, signed with the update key and the version as trusted comment. Loaders of later releases download it to run revisions pinned to this release ([loader-gui.md](loader-gui.md)), so never delete a release's folder while `scripts.injectors` lists it unretired.
- `<version>/sdk-<version>.zip` (`sdk` in the manifests): the SDK the API type-checks revisions against.
- `<version>/injector-linux` (`checker` in the manifests): the API runs it as `injector check` on every revision before pinning it to this release ([injector-and-sandbox.md](injector-and-sandbox.md#check)). Nothing installs it.
- The tarball must hold exactly the files in `FILES` (`src/loader/src/update/archive.rs`): a Linux loader rejects an update with a file it doesn't know or without one it expects, so adding or removing one strands older installs on a manual install.
- `latest.signed.json` `{manifest, signature}` is what the loader reads; one object, so a signature can't pair with another manifest. Uploaded after the packages.
- `latest.json`: the same manifest unsigned, for the webapp's install page. Uploaded last.
- The manifest carries `api_version` (`API_VERSION` in `src/loader/src/api/models.rs`) and per-OS `sha256`, so one signature covers every package.
- `publish` verifies the signature against the keys in `update.rs` before uploading, and checks the published manifests match the uploaded bytes.

## Secrets and keys

- `UPDATE_SIGNING_KEY` lives only on the `release-signing` Environment (should allow only `main`). `SUPABASE_SERVICE_KEY` is only in `publish`'s upload step. `release` uses only the job token, and `notify` the job token and `DISCORD_WEBHOOK_URL`. Keeping them apart means a leaked Supabase key can't ship code.
- The loader trusts the two minisign keys in `PUBLIC_KEYS` (`src/loader/src/update.rs`); verification can't be disabled. The second ("next") private key stays offline.

Rotation (by hand, when the current key is retired or leaked):

1. Set `UPDATE_SIGNING_KEY` to the next private key.
2. `rsign generate -W -p next.pub -s next.key`.
3. `PUBLIC_KEYS` = [old next, new next]; release.
4. Re-sign `src/loader/src/update/signed_fixture.json` (its `build` 0 can never be offered).

A loader trusting neither key needs a manual install.

## MSI (`installer/volcren.wxs`)

- `perUserOrMachine`: per-user `%LOCALAPPDATA%\Programs\VOLCREN` (no UAC, default unattended), per-machine `%ProgramFiles%\VOLCREN`. Windows Installer won't upgrade across modes, so the loader's update reads its install's mode and folder from Windows Installer and passes them on.
- `UpgradeCode` is fixed forever and must match `UPGRADE_CODE` in `src/loader/src/update/msi.rs`.
- MSI version is `<year-2000>.<month>.<minute of month, UTC>` (limit `255.255.65535`); `AllowSameVersionUpgrades` covers re-runs.
- Not code-signed: SmartScreen warns, UAC shows unknown publisher, Smart App Control blocks it.
- WiX pinned to 5.0.2 (MS-RL, no fee). Don't move to v6+ without deciding on its Open Source Maintenance Fee for revenue-generating use.
- CI can't test the dialog, the UAC prompt or injecting from an installed copy; check those on Windows by hand after changing them.
