# LCDSirPlus Development

Audience: maintainers building, testing, packaging, or updating documentation.
This source-only guide contains repository procedures; end-user procedures stay
in [INSTRUCTION-MANUAL.md](INSTRUCTION-MANUAL.md). Version 0.3.0 remains draft
and unreleased. For subsystem ownership use [ARCHITECTURE.md](ARCHITECTURE.md),
and for live release gates use [HARDWARE-ACCEPTANCE.md](HARDWARE-ACCEPTANCE.md).

## Prepare the toolchain

The repository pins Rust 1.97.1, commit
`8bab26f4f68e0e26f0bb7960be334d5b520ea452`, for
`x86_64-pc-windows-msvc`, plus Clippy and rustfmt. Install the matching Microsoft
C++ build tools and run:

```powershell
rustup toolchain install 1.97.1 --profile minimal `
  --component clippy --component rustfmt `
  --target x86_64-pc-windows-msvc
```

Scripts verify the selected version, commit, host, components, and target. They
do not install or update Rust automatically. Direct Rust dependencies are the
Microsoft `windows` crate and the vendored `winres` build dependency.

## Build and test

Run from the repository root:

```powershell
cargo build --workspace -j 1
cargo build --workspace --release --locked -j 1
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -j 1
cargo test --workspace --release --locked -j 1
pwsh -NoProfile -NonInteractive -WindowStyle Hidden -File .\scripts\Test.ps1
```

`scripts/Test.ps1` checks PowerShell syntax, dependency notices, product
identity, module documentation order, formatting, zero Clippy warnings, tests,
release build, public commands, virtual G13 output, and process lifecycle.
Every process the gate launches appears with a hidden window: syntax-check
children run `-WindowStyle Hidden -NonInteractive`, and the GUI lifecycle smoke
launches under a smoke configuration with `preview_mode never` and
`start_minimized 1`, so automation shows no desktop window. The
invalid-configuration smoke is the one exception: its native startup-error
dialog is the assertion.
The virtual and normal lifecycle smokes use temporary diagnostics and profile
directories so they do not touch the operator's logs or recovery journal.
`-ReleaseOnly` stops after release tests and does not package.

Public scripts expose PowerShell help. From the repository root, inspect the
exact parameters and examples before using a less common mode:

```powershell
Get-Help .\scripts\Acquire-InnoSetup.ps1 -Full
Get-Help .\scripts\Acquire-PresentMon.ps1 -Full
Get-Help .\scripts\Test.ps1 -Full
Get-Help .\scripts\Test-ReproducibleBuild.ps1 -Full
Get-Help .\scripts\Package-Test.ps1 -Full
Get-Help .\scripts\Build.ps1 -Full
Get-Help .\scripts\Build-Manual.ps1 -Full
```

`build.rs` seeds `lcdsirplus.txt` beside Cargo executables when it is missing.
Rebuilds preserve an existing file. It does not copy `lcdsirplus.local.txt`.
Installed runs use the per-user configuration path instead.

The binary uses the Windows GUI subsystem. Normal dashboard launch has no
console. One-shot commands attach to a parent console or redirected handles.

## Review architecture changes

- Start in [ARCHITECTURE.md](ARCHITECTURE.md) for ownership and trust boundaries.
- Use [PRODUCT-SPEC.md](PRODUCT-SPEC.md) for required behavior.
- Use [REFERENCE-LAYOUT.md](REFERENCE-LAYOUT.md) for pixel geometry and goldens.
- Use [HARDWARE-ACCEPTANCE.md](HARDWARE-ACCEPTANCE.md) for physical/live checks.
- Keep [CONFIGURATION.md](CONFIGURATION.md) complete with `src/config.rs` and
  `src/parser.rs`.

Renderer changes must update tests and receive visual review. Data-source and
device changes must preserve shutdown, stale-state, and privacy behavior.

## Prepare PresentMon

PresentMon is a release input, not a Cargo dependency:

```powershell
pwsh -NoProfile -File .\scripts\Acquire-PresentMon.ps1
pwsh -NoProfile -File .\scripts\Acquire-PresentMon.ps1 -VerifyOnly
```

`third_party/PresentMon/manifest.json` pins the official v2.5.1 x64 console,
956768-byte size, SHA-256
`9bec3083069f58f911e6a512f4806db51a27bd096103087bc1d05ef54c80a191`,
Intel signature, upstream commit, required flags, and notice files. Acquisition
accepts no service, MSI, GUI, or API package.

Offline release builds must already contain the verified console and notices.
Packaging places one console beside the application. Raw Cargo builds need the
same approved adjacent executable for `presentmon_path auto` testing.

## Prepare Inno Setup

```powershell
pwsh -NoProfile -File .\scripts\Acquire-InnoSetup.ps1
pwsh -NoProfile -File .\scripts\Acquire-InnoSetup.ps1 -VerifyOnly
```

The script verifies official Inno Setup 6.7.3 against
`third_party/InnoSetup/manifest.json`. Release builds extract a fresh temporary
compiler, verify it, use it, and remove it. Compiler binaries are not included
in the source ZIP.

Run `scripts/Acquire-PawnIO.ps1` to download the pinned official prerequisite
before packaging. The build verifies its SHA-256 and Authenticode signer and
embeds it in Setup only. The source and licenses are linked in
`third_party/PawnIO/NOTICE.txt`.

## Build release packages

```powershell
pwsh -NoProfile -File .\scripts\Build.ps1
```

Release packaging requires a clean unchanged Git HEAD. It runs the quality
checks, creates the source ZIP from `git archive` of the captured commit, and produces
deterministic portable/source ZIPs and a versioned setup EXE. The source ZIP is
the committed HEAD, never an overlay of uncommitted worktree files. Each ZIP has
one root, `SOURCE-COMMIT.txt`, and a sorted `PACKAGE-MANIFEST.txt`. The outer
checksum file covers the ZIPs and setup EXE.

Packaging also requires the .NET 10 SDK and .NET Framework 4.8 targeting
pack. `scripts/Build-Thermal.ps1` restores the locked NuGet dependencies and
compares two builds of the local thermal collector before staging it under
`thermal/` in both Windows packages. For a raw Cargo build, use that script
with a scratch `-WorkDir` and the executable's directory as `-OutputRoot`.

`REPRODUCIBILITY.json` records source and tool identities without local paths.
Package validation compares the staged and portable executable, Discord DLL,
and default configuration against both recorded builds. It also verifies that
the source ZIP's raw byte manifest matches the build's input manifest.
The setup is compiled twice and must match byte-for-byte. Static package tests
do not install it.

An existing output directory is preserved as a sibling backup when a release is
published; the build prints its path and does not remove it. For standalone
`Package-Test.ps1 -Mode All`, supply `-ExpectedPortableSha256` from a trusted
source independent of the package directory. The script checks it before
extracting and running the portable smoke checks.

The current document inventories are:

| Package | Documents |
|---|---|
| Installer | `README.md`, `modules.md`, `RELEASE-NOTES.md`, `SECURITY.md`, `LICENSE`, `THIRD_PARTY_LICENSES.txt`, `docs/CONFIGURATION.md`, `docs/INSTRUCTION-MANUAL.md`, `docs/LCDSirPlus-Instruction-Manual.pdf` |
| Portable ZIP | The same nine documents as the installer. |
| Source ZIP | The same nine documents plus `docs/ARCHITECTURE.md`, `docs/DEVELOPMENT.md`, `docs/HARDWARE-ACCEPTANCE.md`, `docs/PRODUCT-SPEC.md`, and `docs/REFERENCE-LAYOUT.md`, all from committed HEAD. |

The installer and portable ZIP also carry PresentMon's `LICENSE.txt` and
`THIRD_PARTY.txt` under `licenses/PresentMon`; the source ZIP carries those
notices under `third_party/PresentMon`.

The installer Start Menu group links to LCDSirPlus, the PDF **Instruction
Manual**, `SECURITY.md` as **Security**, and the uninstaller. The five maintainer
documents, including the acceptance ledger, remain source-only.

## Qualify installer lifecycle

System-changing checks require an explicit switch and elevated PowerShell on a
disposable VM:

```powershell
$setup = (Resolve-Path .\artifacts\release\LCDSirPlus-0.3.0-win-x64-setup.exe).Path
$setupSha = (Get-FileHash -LiteralPath $setup -Algorithm SHA256).Hash.ToLowerInvariant()
$portable = (Resolve-Path .\artifacts\release\LCDSirPlus-0.3.0-win-x64-portable.zip).Path
$sourceIdentity = (& tar.exe -xOf $portable `
  LCDSirPlus-0.3.0-win-x64-portable/SOURCE-COMMIT.txt).Trim()
pwsh -NoProfile -File .\scripts\Package-Test.ps1 -Mode AllUsersQualification `
  -SetupPath $setup -ExpectedSetupSha256 $setupSha `
  -ExpectedSourceIdentity $sourceIdentity -ConfirmSystemMutation
```

Keep the transcript with the setup checksum and source identity. The checks
cover install scope, startup-task ownership, repair, collision refusal,
uninstall, and LocalAppData preservation. Interactive cancellation,
over-the-shoulder approval, and second-account coexistence still need explicit
manual checks where automation cannot reproduce them.
For the all-users path, start setup from a normal desktop, test both the
owner's UAC consent and an administrator approving for another account.
Verify that only same-account approval creates a highest-privilege task,
and repeat without startup selected.
All-users qualification requires an unused `%ProgramFiles%\LCDSirPlus` on
the disposable system. Setup checks directory ownership, write permissions,
and links before accepting that location.
Also verify a same-scope repair refuses a different destination before writes,
and that a post-install maintenance or startup-task failure returns setup exit
code 10. A failed post-install step can leave program files installed.

## Update documentation

`modules.md` is the canonical quick reference for all 50 values. Its table must
contain exactly the `src/config.rs` values in code order and be mirrored exactly
in the instruction manual/PDF. The parser/document inventory has 105 accepted
entries, the default template has 79 active keys, and exactly four advanced
compatibility-only keys are ignored. `scripts/Test.ps1` checks these inventories,
source order, row parity, and required links.

After any Markdown manual change, regenerate the PDF before packaging:

```powershell
pwsh -NoProfile -File .\scripts\Build-Manual.ps1
```

PowerShell 7 and installed Chrome or Edge are required. The script normalizes
PDF timestamps and records the Markdown SHA-256 digest in the PDF metadata.
The test and packaging scripts reject a PDF whose source digest no longer
matches the Markdown.

## Keep notices current

PresentMon retains its own shipped MIT and third-party notices. HWiNFO is used
under vendor terms. LibreHardwareMonitor is MPL-2.0. NVIDIA and AMD interfaces
come from vendor-installed drivers. None of those projects endorses
LCDSirPlus. Update `THIRD_PARTY_LICENSES.txt` only through the separate legal
and dependency review process.

## PR 1 paired build verification

The supported build and test commands select the whole workspace. The application
and `lcdsirplus_discord.dll` are a paired output; both are covered by the
reproducibility evidence and staged package inventories. `Test.ps1` respects
`CARGO_TARGET_DIR` and performs a credentials-free ABI handshake against the DLL
beside the built EXE. Missing-DLL tests use an explicitly absent fixture path;
do not move DLLs out of `deps` to make a suite pass.
