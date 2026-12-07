# Code signing policy

## Windows — SignPath Foundation (application pending)

Planned statement (required by the program if approved):

> Free code signing provided by SignPath.io, certificate by SignPath Foundation

### What gets signed

Only LCDSirPlus-authored binaries built from this repository by CI:

- `LCDSirPlus-<version>-win-x64-setup.exe` (Inno Setup installer)
- `LCDSirPlus.exe`
- `lcdsirplus_discord.dll`
- `thermal/LCDSirPlus.Thermal.exe`

The signed file set is declared in
[`.signpath/artifact-configurations/default.xml`](../.signpath/artifact-configurations/default.xml).

### What does NOT get signed

Bundled prerequisite and third-party binaries keep their own publisher
signatures and are never signed with the Foundation certificate:

- the PawnIO driver prerequisite (signed by its publisher; the installer
  verifies it by hash and signature),
- `PresentMon.exe` and its license files,
- `LibreHardwareMonitorLib.dll`, `HidSharp.dll`, `BlackSharp.Core.dll`,
  `DiskInfoToolkit.dll`, `RAMSPDToolkit-NDD.dll`,
- Microsoft .NET runtime assemblies (`System.*.dll`).

These components are acquired and verified by hash (and, where the publisher
signs them, by signature) in `scripts/Acquire-*.ps1`; the build fails closed
if a pinned component is missing or tampered with.

### Build and signing process

- Release artifacts are built from this repository by GitHub Actions
  (`.github/workflows/release.yml`) on tagged releases.
- Only CI-built artifacts are submitted to SignPath for signing.
- The private key is held by SignPath Foundation on an HSM; this project
  stores no key material.
- Signing replaces the loose binaries before package assembly so the
  portable ZIP and installer embed the signed files (see
  [SIGNPATH-APPLICATION.md](SIGNPATH-APPLICATION.md)).

### Team roles (single-maintainer project)

- **Authors:** [@InsecurePassword](https://github.com/InsecurePassword) —
  commit access; may modify the repository without additional review.
- **Reviewers:** [@InsecurePassword](https://github.com/InsecurePassword) —
  all changes proposed by non-committers (pull requests) are reviewed by the
  maintainer before merge.
- **Approvers:** [@InsecurePassword](https://github.com/InsecurePassword) —
  each signing request requires explicit maintainer approval.

### Security

- Multi-factor authentication is enabled on the GitHub account (and will be
  enabled on the SignPath account once approved).
- The repository is public, the license is MIT (OSI-approved), and release
  binaries are downloadable for free from
  [GitHub Releases](https://github.com/InsecurePassword/LCDSirPlus/releases).
- Builds are reproducible: `REPRODUCIBILITY.json` ships with every release.