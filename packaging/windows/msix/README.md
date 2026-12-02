# The Microsoft Store package

Keyhold reaches Windows two ways: `KeyholdSetup.exe` on the GitHub release (Inno Setup, unsigned)
and the Microsoft Store. The Store signs the MSIX it publishes, so a person who installs from there
sees no SmartScreen warning. This folder is the Store package.

| File | What it is |
|---|---|
| `AppxManifest.xml` | the package manifest, with `@...@` placeholders for the identity and version |
| `make-msix.ps1` | copies `keyhold.exe`, `keyhold-launch.exe` and the logos into a staging folder, fills the manifest and runs `makeappx` from the Windows SDK |
| `Assets/` | the logos the manifest names, made from `assets/icon.png` |

## What the manifest does

- **One application, two programs.** `keyhold-launch.exe` is the Start menu entry and opens
  `keyhold://` links, as with the installer. `keyhold.exe` is reached through the execution alias
  `keyhold`, an extension of that same application (the Store rejects an application with no Start
  menu entry), which Windows puts in `%LOCALAPPDATA%\Microsoft\WindowsApps` (already on the PATH). The
  package's own folder (`C:\Program Files\WindowsApps\<package_version>\`) changes with every update
  and cannot be run from outside, which is why `src/package.rs` makes the agent's
  `claude mcp add` command name the alias when Keyhold runs packaged.
- **The real AppData.** `FileSystemWriteVirtualization` off, with the restricted capability
  `unvirtualizedResources`: the vault stays in `%LOCALAPPDATA%\Keyhold`, the same place the
  installer uses, so moving from one to the other finds the same vault, and uninstalling does not
  take it away. Requires Windows 10 1903, which is the `MinVersion`.
- **Full trust** (`runFullTrust`): Keyhold is an ordinary desktop program that serves its interface
  on `127.0.0.1` and talks to the agent through a named pipe.

The two restricted capabilities need a line each in the certification notes when submitting.

## Building

On Windows, after `cargo build --release`:

```powershell
# A test build, signed with a certificate of your own whose subject is the -Publisher:
packaging\windows\msix\make-msix.ps1 -Version 1.3.0 -Out dist\Keyhold.msix -Pfx test.pfx -PfxPassword ...

# The Store build, with the identity from Partner Center (Product identity page), not signed:
packaging\windows\msix\make-msix.ps1 -Version 1.3.0 -Out dist\Keyhold.msix `
  -Name '<Package/Identity/Name>' -Publisher '<Package/Identity/Publisher>' `
  -PublisherDisplayName '<Package/Properties/PublisherDisplayName>'
```

The release workflow does both on every run: it builds the Store package from the repository
variables `MSIX_IDENTITY_NAME`, `MSIX_PUBLISHER` and `MSIX_PUBLISHER_DISPLAY_NAME` (a test identity
while they are missing) and keeps it as the run's `store-msix` artifact, and it installs a signed
test copy and runs `keyhold --version` through the alias.

## Submitting

Download `store-msix` from the release's workflow run and upload `Keyhold.msix` in Partner Center.
The Store reviews each update (up to three business days) before it reaches anyone.
