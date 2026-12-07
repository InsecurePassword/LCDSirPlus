# SignPath Foundation application and setup

Working document for the maintainer. It pre-fills the application form and
lists everything that must exist before signing can be enabled in CI.

## 1. Application form (signpath.org/apply)

| Field | Answer |
| --- | --- |
| Project / repository URL | https://github.com/InsecurePassword/LCDSirPlus |
| License | MIT (OSI-approved); `LICENSE` file present |
| Download / release URL | https://github.com/InsecurePassword/LCDSirPlus/releases (free) |
| Description | Windows dashboard for the Logitech G13 LCD. Distributes a setup installer and a portable ZIP built from this public repository by GitHub Actions. |
| Artifacts to sign | `LCDSirPlus-<ver>-win-x64-setup.exe`, `LCDSirPlus.exe`, `lcdsirplus_discord.dll`, `thermal/LCDSirPlus.Thermal.exe` |
| Build system | GitHub Actions, GitHub-hosted Windows runners (`.github/workflows/release.yml`) |
| Reproducibility | `REPRODUCIBILITY.json` shipped with each release; two isolated builds must be byte-identical |
| Contact email | (maintainer email — fill in) |

## 2. Prerequisites already in place

- Public repository, OSI license, free downloads, actively maintained.
- MFA active on the GitHub account.
- CI release workflow: `.github/workflows/release.yml` (tag + manual trigger).
- Code-signing policy: [CODE-SIGNING.md](CODE-SIGNING.md).
- Artifact configuration: `.signpath/artifact-configurations/default.xml`.
- Reproducible-build evidence in every release.

## 3. After approval — SignPath control plane

1. Create the SignPath organization and a project (slug e.g. `LCDSirPlus`).
2. Link **GitHub.com** as a trusted build system to the organization/project.
3. Add the artifact configuration from `.signpath/artifact-configurations/default.xml`.
4. Create a **test-signing** policy first, then a **release-signing** policy
   restricted to the release branch/tags.
5. Create an API token for a submitter user; store it as the GitHub Actions
   secret `SIGNPATH_API_TOKEN`.
6. Store the organization ID as the GitHub Actions variable
   `SIGNPATH_ORGANIZATION_ID`.
7. Enable MFA on the SignPath account.

## 4. Enabling signing in CI (the one blocked piece)

Signing must replace the loose binaries **before** package assembly, so the
portable ZIP and installer embed signed files. Recommended wiring inside
`scripts/Build.ps1`, between the verified build and the package trees:

1. After `Test-ReproducibleBuild.ps1` produces `LCDSirPlus.exe` and
   `lcdsirplus_discord.dll` (and after the thermal build), submit them to
   SignPath and wait for the signed copies.
2. Package the signed copies into the portable tree and the Inno payload.
3. Recompute `SHA256SUMS` over the final (signed) payload — the existing
   `hash\tsize\tname` format in `Build.ps1`.

Until then the release workflow publishes unsigned draft releases; enable the
SignPath submit step (action `signpath/github-action-submit-signing-request@v3`,
see docs.signpath.io/trusted-build-systems/github) only once items in section 3
exist.

## 5. First signed release

1. Cut a tag, let CI produce the draft release.
2. Approve the signing request (Approver role = maintainer).
3. Verify signatures (`Get-AuthenticodeSignature`), republish checksums.
4. Publish the release and answer issue #2 with the signed link and Smart App
   Control guidance (no per-app bypass; SAC can be toggled; signed builds are
   not blocked).