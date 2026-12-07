# Code signing policy

## Windows — SignPath Foundation (application pending)

LCDSirPlus plans to use SignPath Foundation for code signing, subject to
approval. The current LCDSirPlus installer and application binaries are
unsigned. If approved:

> Free code signing provided by [SignPath.io](https://about.signpath.io),
> certificate by [SignPath Foundation](https://signpath.org).

### What gets signed

Only LCDSirPlus-authored binaries built from this repository by CI:

- `LCDSirPlus-<version>-win-x64-setup.exe` (Inno Setup installer)
- `LCDSirPlus.exe`
- `lcdsirplus_discord.dll`
- `thermal/LCDSirPlus.Thermal.exe`

The proposed file set is listed in
[`.signpath/artifact-configurations/default.xml`](../.signpath/artifact-configurations/default.xml).

### What does NOT get signed

Third-party binaries keep any upstream signatures and are outside the
Foundation signing scope. The build verifies the official PawnIO prerequisite
and Intel's PresentMon by hash and publisher signature. Setup checks the
embedded PawnIO installer's hash again before running it. HidSharp and the
Microsoft `System.*.dll` assemblies carry their own publisher signatures.
The upstream LibreHardwareMonitorLib, BlackSharp.Core, DiskInfoToolkit, and
RAMSPDToolkit-NDD DLLs in the current build are unsigned.

### Build and signing process

- The [GitHub Actions release workflow](../.github/workflows/release.yml)
  builds and tests release packages on GitHub-hosted Windows runners.
- Only CI-built artifacts are submitted to SignPath for signing.
- The private key is held by SignPath Foundation on an HSM; this project
  stores no key material.
- The planned pipeline signs app binaries before packaging, then signs
  the assembled installer and verifies the final packages.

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
- The workflow produces `REPRODUCIBILITY.json` with its build artifacts.

### Privacy policy

Dashboard readings and settings are processed locally. LCDSirPlus does not
send analytics or automatically upload diagnostics. The optional network
quality probe is off by default; enabling it sends ICMP or TCP traffic to the
configured destination. See the [network probe settings](CONFIGURATION.md).

Connecting Discord is optional. If you authorize Discord, LCDSirPlus uses
Discord Desktop locally and sends requests to Discord over HTTPS to exchange
and refresh authorization tokens. Discord's handling of data is covered by
its [privacy policy](https://discord.com/privacy). See
[Connect Discord](INSTRUCTION-MANUAL.md#connect-discord) and
[Security](../SECURITY.md#limit-data-exposure) for data handling, local
credentials, and diagnostic sharing.
