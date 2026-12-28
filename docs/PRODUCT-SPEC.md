# LCDSirPlus 0.4.31 Product Specification

Status: **Draft / Unreleased**. Existing b7 downloads are older. Final
downloadable package testing remains pending.

Audience: maintainers deciding whether source and package behavior satisfy the
0.4.31 contract. See [ARCHITECTURE.md](ARCHITECTURE.md) for implementation
ownership, [REFERENCE-LAYOUT.md](REFERENCE-LAYOUT.md) for fixed geometry, and
[HARDWARE-ACCEPTANCE.md](HARDWARE-ACCEPTANCE.md) for unpublished release gates.
User procedures remain in [INSTRUCTION-MANUAL.md](INSTRUCTION-MANUAL.md).

## Product purpose

LCDSirPlus is a Windows 11 x64 dashboard for the Logitech G13 and G15 v1
160x43 monochrome LCDs. It keeps useful system, game, device, network, and voice information visible
while another display is occupied. The preview provides the same dashboard
without a G13 or G15 v1.

The dashboard runs at normal privileges at sign-in. The optional installed
task elevates the thermal helper for its owning administrator. Setup installs the
official PawnIO driver only when absent. The dashboard opens no incoming
network listener.

## User-visible layout

Every layout has a compact Windows-local date/time header, a fixed main reading
area, and four button-aligned lower slots.

The header and `CLOCK` use the current user's Windows Short time pattern without
independently adding seconds.

- Layout 1: CPU/RAM and GPU/VRAM halves.
- Layout 2: CPU/RAM, GPU/VRAM, and outgoing/incoming thirds.
- Layout 3: CPU/RAM and incoming/outgoing halves.

`main_display` accepts `1..3`, defaults to `1`, and applies after a valid settings
save. Network bars in layouts 2 and 3 show current throughput. Download/inbound
uses `network_graph_ceiling_download_mbps`; upload/outbound uses
`network_graph_ceiling_upload_mbps`. Both default to `1000`, accept finite
`1..100000` values, and scale utilization independently. For example, a
1000-down/40-up plan uses `1000` and `40`. The values are configured plan rates,
not auto-detected limits. One CPU domain uses one full-height CPU bar. Two
domains use Cache and Frequency bars. Manual CCD topology requires both
processor lists to be automatic or both to be explicit, disjoint `0..63` lists.

Download maps to `NET_IN_GRAPH`, the inbound/top half of `NET_GRAPH`, layout 2
IN, and layout 3 NET IN. Upload maps to `NET_OUT_GRAPH`, the outbound/bottom half
of `NET_GRAPH`, layout 2 OUT, and layout 3 NET OUT. Numeric network readings and
network telemetry/history are unchanged. The active legacy
`network_graph_ceiling_mbps` spelling sets both directional values at its parse
position. Later assignments win sequentially through includes; same-spelling
duplicates within one file remain invalid.

The button registry contains exactly 51 values in `src/config.rs` order. Their
descriptions appear in the canonical [modules.md](../modules.md) quick reference
and are mirrored exactly in the instruction manual/PDF. Graphs cover the trailing
30 seconds. There is no layout editor or plug-in system.

## Button behavior

- Physical button 1 through 4 cycles its matching slot forward.
- Preview left-click cycles forward; right-click cycles backward.
- A changed slot list keeps the selected value when it still exists.
- Button 4 cycles slot 4 like every other button; the retired acknowledgement
  step owned no input.
- Safe mode keeps harmless cycling available.

The stored selection is not always the value rendered. Dynamic substitution in
the shared slot resolver temporarily shows the next eligible configured value
without changing slot state when:

- selected `PROC_HANG` has no target;
- `presentmon_deferred 1` and the selected PresentMon value is unavailable.

The resolver skips inactive `PROC_HANG`. PresentMon deferral also skips other
unavailable PresentMon values. `DISCORD` is never a temporary replacement.
No eligible value shows `CLEAR`.
With `presentmon_deferred 0`, the selected PresentMon pane remains visible with
its native inactive message.

## G13/G15 operation

Connection modes are `auto`, `sdk`, `hid`, and `virtual`. `auto` selects the
trusted Logitech LCD SDK when validated exact `LCore.exe` is present; otherwise,
it attempts direct HID. Direct HID requires both exact `LCore.exe` and
`logi_lamparray_service.AMD64.exe` to be absent and fails closed if process
enumeration fails. Explicit physical modes do not switch to one another.
Device discovery and direct HID never stop Logitech software. Separate
one-shot recovery can restart a verified, unresponsive Logitech Gaming
Software process as described in the instruction manual.

Hardware discovery scans at most 256 HID interfaces until the first exact G13
or G15 v1 match. It reports that candidate plus preceding rejection reasons, omits device
paths, performs no writes, and does not inspect competing processes. Discovery
cannot establish ownership.

Device loss triggers reconnect with a configured capped delay. Unchanged frames
are not resubmitted. Only one normal or direct-HID runtime can run in a Windows
session.

## Reading sources

Windows supplies date/time, CPU load, memory, network throughput, audio, disk,
connections, system battery, and page-read pressure. XInput supplies controller
battery. Installed NVIDIA or AMD drivers supply GPU load, video memory,
temperature, and available power values.

HWiNFO is optional and read only through user-configured exact label pairs.
LibreHardwareMonitor prefers the desktop app's loopback server and falls back
to the bundled collector when HTTP is off or unavailable. The collector
requires an existing, accessible PawnIO driver. Both LibreHardwareMonitor
paths use exact or limited automatic sensor selection.

Headset battery support is limited to exact documented SteelSeries
Arctis/GameBuds wireless USB receiver profiles. Bluetooth-only, wired, unknown,
or name-only matches are unsupported.

Network quality probing is off by default. When enabled, it sends ICMP or TCP to
one configured IP literal. Safe mode sends no probe traffic.

`PROVIDER_STATUS` reports tracked normal-dashboard sources that may be disabled,
unconfigured, disconnected, or otherwise not ready as `DOWN`; `DOWN` is not
necessarily a failure. A draft default setup can therefore show Discord and the
disabled hung action as down. In safe mode it summarizes only the safe-mode
dashboard source set and reports that healthy restricted state as `OK`.

## PresentMon behavior

PresentMon is enabled by default and is included in release packages. It supplies
frame and game-session values while capture is active. Game selection is
automatic and requires no user-maintained game list.

`presentmon_deferred` defaults on, so an unavailable FPS screen can temporarily
show another configured option without changing the saved selection.
`presentmon_persist` defaults off as the normal game preference. When a valid
NVIDIA App game list is available, ordinary desktop apps are rejected. If the
list is unavailable, automatic fallback may still select another app. Enabling
persist allows desktop apps even when the game list is available. The selected
filename and FPS may appear, and old readings are not preserved. Disabling
PresentMon prevents filename and FPS exposure.

Catalog parsing is local and read only and does not log catalog names or paths.
The fingerprint field remains required and boolean-typed, but a potentially
stale false value is tolerated only for an otherwise-eligible noncreative,
OPS-supported, nonmanual exact safe path matching the live executable.

Values become stale after five seconds without frames and expire after another
five seconds. Advanced selection and privacy rules are documented in
[CONFIGURATION.md](CONFIGURATION.md), [SECURITY.md](../SECURITY.md), and
[ARCHITECTURE.md](ARCHITECTURE.md).

## Discord behavior

Discord Desktop voice state is optional. Each user supplies a developer
application and authorizes each Discord account. The numeric client ID is public.
The generic OAuth exchange requires a client secret supplied only through the
temporary masked environment workflow.

Credentials are separated by immutable Discord user ID and protected for the
current Windows account. The local Discord process, user, session,
executable, signature, and publisher are checked before use. Authorization opens
no browser or callback listener. LCDSirPlus reads voice state only and publishes
no Rich Presence. The explicitly selected `DISCORD` slot shows compact voice
activity. The opt-in `discord_fulldash` setting instead shows active speakers
across the entire display and restores the dashboard when they stop. Without
either display mode in use, the app does not demand voice monitoring.

## No ordinary alerts, and safe mode

LCDSirPlus displays readings; it does not judge them. The non-hang warning and
alert subsystem and the bottleneck classifier were removed from the product, not
disabled: no CPU/GPU temperature, RAM/VRAM, disk, or battery sample can create an
alert episode, severity verdict, flash cycle, full-screen warning, sticky banner,
or acknowledgement obligation, and no reading is classified as a bottleneck.
Removing them also removed their exclusive cost: no provider is sampled, kept at
full cadence, or woken for a deleted alarm, and no alarm state survives a
configuration reload, because none exists.

Ordinary monitoring is unchanged. Every selected reading keeps its normal value,
bar, graph, and explicit `N/A`/`STALE`/`UNAVAILABLE` state, including
temperatures, THERMALS, headset/controller/system battery states, power, disk,
network, FPS, audio, and stutter counts. `cpu_temp_max_c` and `gpu_temp_max_c`
remain graph scales only.

Ordinary readings do not intercept hung-window input or cover its panel. The
opt-in Discord overlay does not count as displaying a hung-window target.

Safe mode restricts the dashboard snapshot to Windows-local date/time, native
CPU and RAM, the fixed layout shell, and the safe-mode health marker. It starts
no optional data-source, Discord, probe, startup-change, hung-target, or
termination work. Preview and slot cycling remain available.

## Hung-window behavior

Detection and destructive action default off. When enabled, only repeatedly
unresponsive visible top-level windows outside fixed/configured exclusions can
be offered. The detector cannot terminate a process.

The selected `PROC_HANG` slot owns the physical button. Button-down binds the
exact displayed target. A short release changes detail or target. A continuous
hold requests termination at `hang_hold_ms` after all checks repeat. Recovery,
selection or identity change, device loss, settings change, disable, or safe mode
cancels the press. The action never elevates and can lose unsaved work.

Physical-button testing with a disposable child remains pending.

## Configuration, diagnostics, and install

Valid settings saves replace runtime settings. Invalid saves leave the last
valid version active. Installed configuration is under
`%LOCALAPPDATA%\LCDSirPlus\Config`; portable/development configuration is beside
the executable. Explicit `--config` wins.

Diagnostics is offline, capped at 1 MiB, and built from a fixed allowlist. It
reads no configuration and starts no hardware, optional source, network, Discord,
or action work. Private content and identifiers are excluded.

Setup requires elevation and installs for all users. Installed startup uses an
owned, highest-privilege sign-in task. Portable startup uses only its exact current-user Run
value. Update and repair preserve LocalAppData. Uninstall removes installed
files, shortcuts, and the owned task while preserving configuration, logs, and
credentials.

## Non-goals

- G19 color LCD support.
- Display hooking or kernel sensor drivers.
- Remote monitoring or control.
- Arbitrary scripts, plug-ins, or third-party button modules.
- A visual layout editor.
- A user-maintained game list.
