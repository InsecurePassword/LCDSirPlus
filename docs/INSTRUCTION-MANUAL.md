# LCDSirPlus 0.4.31 Instruction Manual

> LCDSirPlus release packages are unsigned. Verify the supplied SHA-256
> checksum before running or extracting a download.

LCDSirPlus runs on Windows 11 x64. A Logitech G13 or G15 v1 is needed only for the
physical LCD and buttons. The virtual preview works without one.

Start here: [verify a download](#verify-a-download),
[install or extract it](#install-or-run-portable), then follow
[first start](#start-lcdsirplus-the-first-time).

## Contents

- [Read display messages](#read-display-messages)
- [Verify a download](#verify-a-download)
- [Install or run portable](#install-or-run-portable)
- [Start LCDSirPlus the first time](#start-lcdsirplus-the-first-time)
- [Open and edit settings](#open-and-edit-settings)
- [Button option guide](#button-option-guide)
- [Show game FPS](#show-game-fps)
- [Set up CPU temperature](#set-up-cpu-temperature)
- [Connect devices and network data](#connect-devices-and-network-data)
- [Understand PROVIDER_STATUS](#understand-provider_status)
- [Connect Discord](#connect-discord)
- [Use safe mode](#use-safe-mode)
- [Run command-line tools](#run-command-line-tools)
- [Check a Logitech G13 or G15 v1](#check-a-logitech-g13-or-g15-v1)
- [Fix common problems](#fix-common-problems)
- [Update or uninstall](#update-or-uninstall)

## Read display messages

- `N/A`: the required device or software is not configured, connected, or
  returning a usable reading. Check the requirement in
  [the button option guide](../modules.md).
- `STALE`: the displayed value is old because updates stopped. Do not trust it;
  check the required device or software.
- `OFFLINE`: a supported device is disconnected or turned off.
- `DISABLED`: the feature or safe mode turned the data source off.
- `IDLE`: no active PresentMon game session.
- `CLEAR`: no available temporary button option.
- `DOWN`: one or more tracked sources are disabled, unconfigured,
  disconnected, or unavailable. Optional sources you do not use can count as
  down, so this is not necessarily a failure.
- `NO DONGLE`: no supported SteelSeries wireless receiver was found.
- `UNKNOWN`: Windows did not provide a usable system battery state.
- `AC ONLY`: AC power is connected and Windows reports no battery.
- `NO BAT`: AC power is disconnected and Windows reports no battery.
- `CHG`: the system battery is charging; a percentage follows.
- `AC`: the system is on AC power; a battery percentage follows.
- `BAT`: the system is on battery power; a percentage follows.
- `OK`: all sources included in the current status summary are ready. In safe
  mode, this means the restricted safe-mode dashboard is healthy.
- `WIRED`: an XInput controller is connected by cable, so no battery percentage
  is available.
- `MUTED`: the default Windows microphone is muted.
- `LIVE`: the default Windows microphone is not muted.

In safe mode, optional panels can show inactive states such as `DISABLED`,
`OFFLINE`, `N/A`, or `CLEAR`. These states describe the restricted dashboard;
they do not mean safe mode itself failed.

## Verify a download

The LCDSirPlus packages are unsigned. Open Terminal in the folder containing
the package and
`LCDSirPlus-0.4.31-SHA256SUMS.txt`, then run the matching command:

```powershell
Get-FileHash .\LCDSirPlus-0.4.31-win-x64-setup.exe -Algorithm SHA256
Get-FileHash .\LCDSirPlus-0.4.31-win-x64-portable.zip -Algorithm SHA256
```

The displayed hash must exactly match the line for the same filename in the
checksum file. Do not run or extract the package if the filename is missing or
the hash differs. The ZIP also has `PACKAGE-MANIFEST.txt`, which lists
every file's checksum and size. PresentMon has its own Intel signature.

## Install or run portable

### Install for all users

Exit LCDSirPlus, then run `LCDSirPlus-0.4.31-win-x64-setup.exe`.

- Approve the Windows administrator prompt. Setup installs to the protected
  `%ProgramFiles%\LCDSirPlus` folder.
- Start Menu shortcuts for LCDSirPlus, this manual, and the security guide are
  selected by default, as is **Start LCDSirPlus when I sign in (administrator thermal helper)**.
- The desktop shortcut is optional.

The install also includes `SECURITY.md`, `RELEASE-NOTES.md`, and
`modules.md` in the program folder.

Setup checks for PawnIO and runs the bundled official signed installer only if
it is missing. Existing versions are left alone. Restart Windows if Setup
reports that PawnIO needs it. PawnIO is shared with other applications and is
not removed by the LCDSirPlus uninstaller.

The optional sign-in task starts the thermal helper with highest privileges
and launches the dashboard with the signed-in administrator's normal Windows
token. There is no separate UAC prompt at each sign-in. If a different administrator
supplies credentials for your standard-user account, clear the startup option
and launch LCDSirPlus from Start. Setup never assigns your startup task
to the approving account.

The first installed start creates this user-owned file only if it is missing:

```text
%LOCALAPPDATA%\LCDSirPlus\Config\lcdsirplus.txt
```

Updates and repairs do not replace it.

### Run the portable package

1. Extract the ZIP to a folder on a local drive.
2. Open the folder in File Explorer.
3. Right-click empty space and select **Open in Terminal**.
4. Run `.\LCDSirPlus.exe --preview`.

Keep `LCDSirPlus.exe`, `lcdsirplus_discord.dll`, `PresentMon.exe`, `lcdsirplus.txt`, `SECURITY.md`,
`RELEASE-NOTES.md`, `modules.md`, and the `docs` folder together.
Portable use creates no installer-owned shortcuts.

## Run commands from the correct folder

Commands beginning with `.\LCDSirPlus.exe` must run in the folder containing
that executable. Use **Open in Terminal** there first.

For either an installed or portable copy, open Terminal in the folder that
contains `LCDSirPlus.exe`. All command examples below are package-relative and
use `.\LCDSirPlus.exe`.

## Start LCDSirPlus the first time

### Installed copy

Open **Start**, find **LCDSirPlus**, and select it.

### Portable copy

Double-click `LCDSirPlus.exe`, or run it from the open Terminal.

Expected result:

- The LCDSirPlus tray icon appears.
- Without a G13 or G15 v1, the preview appears automatically.
- With a working physical G13 or G15 v1 connection, the preview normally starts hidden.
- Left-click the tray icon to show or hide the preview.
- Right-click it for **Toggle Preview** and **Exit**.
- Closing the preview window exits LCDSirPlus.
- Showing or clicking the preview does not take keyboard focus from the active
  game or app.

Only one normal LCDSirPlus process can run in one Windows session.

## Open and edit settings

### Installed copy

1. Press **Win+R**.
2. Enter `%LOCALAPPDATA%\LCDSirPlus\Config` and press Enter.
3. Right-click `lcdsirplus.txt`.
4. Select **Open with**, then **Notepad**.

### Portable copy

Open `lcdsirplus.txt` beside `LCDSirPlus.exe` in Notepad.

Save after editing. Valid changes apply automatically. An invalid change is
rejected, and the last valid settings remain active. Validate with:

```powershell
.\LCDSirPlus.exe --validate-config
```

An explicit file can be checked with:

```powershell
.\LCDSirPlus.exe --validate-config --config .\lcdsirplus.txt
```

The format uses one setting followed by values. `#` starts a comment. Quote a
value that contains spaces. See [CONFIGURATION.md](CONFIGURATION.md) for every
key, default, range, and include-file rule.

## Choose layouts and button options

Set one main layout:

```text
main_display 1
```

- `1`: CPU/RAM and GPU/VRAM halves.
- `2`: CPU/RAM, GPU/VRAM, and incoming/outgoing thirds.
- `3`: CPU/RAM and incoming/outgoing halves.

By default, layouts 2 and 3 place incoming (`IN` / `NET IN`) on top and
outgoing (`OUT` / `NET OUT`) below. Set `network_bars_swap 1` to swap them so
outgoing appears on top and incoming appears below across both layouts:

```text
network_bars_swap 0
# or put OUT on top and IN below:
network_bars_swap 1
```

All three keep the date/time header and four lower button slots. Set the network
ceilings to your internet plan's downstream and upstream Mbps; LCDSirPlus does
not auto-detect them. For a 1000-down/40-up plan:

```text
network_graph_ceiling_download_mbps 1000
network_graph_ceiling_upload_mbps 40
```

Download is inbound/IN: `NET_IN_GRAPH`, the top half of `NET_GRAPH`, layout 2
IN, and layout 3 NET IN. Upload is outbound/OUT: `NET_OUT_GRAPH`, the bottom half
of `NET_GRAPH`, layout 2 OUT, and layout 3 NET OUT. Each direction reaches full
utilization independently at its own ceiling. Numeric `NET_IN`, `NET_OUT`, and
`NET_BOTH` readings do not change.

Old `network_graph_ceiling_mbps` lines remain active and set both directions at
that point in file/include order. A later directional line replaces only its
direction; a later legacy line replaces both. Use the two directional lines for
new configurations. Both directional defaults are `1000`, and all three
spellings accept finite values from `1` through `100000`.

The header and `CLOCK` use your current Windows time preference, including the
Windows 12/24-hour selection (for example, `2:25 PM` or `14:25`). Set
`clock_time_format` to choose between hours and minutes (`HH:mm`, default) or
include seconds (`HH:mm:ss`):

```text
clock_time_format HH:mm
# or with seconds:
clock_time_format HH:mm:ss
```

Changes to `clock_time_format` and to your Windows preference apply while
LCDSirPlus runs. The legacy `time_format` key stays ignored for compatibility.

Set `cpu_bar_mode` to choose between the combined CPU bar (or automatic
dual-CCD Cache/Frequency bars on supported CPUs, `combined`, default) and an
auto-detected array of 1 px horizontal per-core bars (`per_core`, adapting across
2, 4, 6, 8, and higher physical core counts in all three `main_display`
layouts):

```text
cpu_bar_mode combined
# or per physical core:
cpu_bar_mode per_core
```

Changes to `cpu_bar_mode` apply while LCDSirPlus runs.

Each slot is an ordered list for one physical button and preview area:

```text
slot_0  HEADSET_BATTERY CPU_TEMP CONTROLLER_BATTERY
slot_1  FPS_CURRENT NET_BOTH NET_GRAPH FRAME_TIME SESSION_TIME
slot_2  PROC_HANG FPS_1LOW DISK_IO DISK_IO_GRAPH GPU_TEMP PING JITTER AUDIO
slot_3  THERMALS POWER_LIMIT
```

A short physical press moves forward. Preview left-click moves forward and
right-click moves backward. `PROC_HANG` can appear only once across all slots.

### Button option guide

The quick reference in [modules.md](../modules.md) mirrors this table exactly.
In an installed or portable package, open `modules.md` beside `LCDSirPlus.exe`.

| Option | Description |
|---|---|
| `HEADSET_BATTERY` | Shows battery and connection. What you need: A supported SteelSeries Arctis/GameBuds wireless USB receiver. |
| `CONTROLLER_BATTERY` | Shows controller battery or WIRED. What you need: A controller that Windows recognizes as an Xbox (XInput) controller. |
| `FPS_CURRENT` | Shows current FPS. What you need: PresentMon, included in the release packages. |
| `FPS_1LOW` | Shows common FPS slowdowns. What you need: PresentMon, included in the release packages. |
| `FPS_01LOW` | Shows rarer severe FPS slowdowns. What you need: PresentMon, included in the release packages. |
| `FRAME_TIME` | Shows frame time and a 30-second graph. What you need: PresentMon, included in the release packages. |
| `CPU_TEMP` | Shows CPU temperature. What you need: HWiNFO or LibreHardwareMonitor, installed and set up separately. |
| `GPU_TEMP` | Shows GPU temperature. What you need: An NVIDIA/AMD graphics driver, or LibreHardwareMonitor set up separately. |
| `NET_IN` | Shows the current incoming rate. What you need: Built into Windows and LCDSirPlus; no extra software. |
| `NET_OUT` | Shows the current outgoing rate. What you need: Built into Windows and LCDSirPlus; no extra software. |
| `NET_BOTH` | Shows incoming plus outgoing. What you need: Built into Windows and LCDSirPlus; no extra software. |
| `NET_IN_GRAPH` | Shows incoming traffic for 30 seconds. What you need: Built into Windows and LCDSirPlus; no extra software. |
| `NET_OUT_GRAPH` | Shows outgoing traffic for 30 seconds. What you need: Built into Windows and LCDSirPlus; no extra software. |
| `NET_GRAPH` | Shows both network directions for 30 seconds. What you need: Built into Windows and LCDSirPlus; no extra software. |
| `PING` | Shows the latest network delay. What you need: The optional network probe, enabled and configured separately. |
| `JITTER` | Shows network delay variation. What you need: The optional network probe, enabled and configured separately. |
| `PACKET_LOSS` | Shows the percentage of failed checks. What you need: The optional network probe, enabled and configured separately. |
| `MIC_STATUS` | Shows LIVE or MUTED. What you need: Built into Windows and LCDSirPlus; no extra software. |
| `AUDIO` | Shows default output volume. What you need: Built into Windows and LCDSirPlus; no extra software. |
| `SESSION_TIME` | Shows active game-session time. What you need: PresentMon, included in the release packages. |
| `SESSION_SUMMARY` | Shows session time and stutters. What you need: PresentMon, included in the release packages. |
| `CLOCK` | Shows time using the Windows Short time format. What you need: Built into Windows and LCDSirPlus; no extra software. |
| `GAME_NAME` | Shows the selected game or app filename. What you need: PresentMon, included in the release packages. A filename may appear under either persist setting; set `presentmon_enabled 0` to prevent this exposure. |
| `PROVIDER_STATUS` | Shows unavailable tracked data sources or OK. What you need: Built into Windows and LCDSirPlus; no extra software. |
| `DISCORD` | Shows selected Discord voice speakers and optional channel title without taking over the screen. What you need: Discord Desktop and an authorized configured application. |
| `CPU_LOAD` | Shows total CPU use. What you need: Built into Windows and LCDSirPlus; no extra software. |
| `RAM_USAGE` | Shows memory use and capacity. What you need: Built into Windows and LCDSirPlus; no extra software. |
| `GPU_LOAD` | Shows GPU use. What you need: An NVIDIA or AMD graphics driver. |
| `VRAM_USAGE` | Shows video memory use and capacity. What you need: An NVIDIA or AMD graphics driver. |
| `CPU_LOAD_GRAPH` | Shows CPU use for 30 seconds. What you need: Built into Windows and LCDSirPlus; no extra software. |
| `GPU_LOAD_GRAPH` | Shows GPU use for 30 seconds. What you need: An NVIDIA or AMD graphics driver. |
| `CPU_TEMP_GRAPH` | Shows CPU temperature for 30 seconds. What you need: HWiNFO or LibreHardwareMonitor, installed and set up separately. |
| `GPU_TEMP_GRAPH` | Shows GPU temperature for 30 seconds. What you need: An NVIDIA/AMD graphics driver, or LibreHardwareMonitor set up separately. |
| `VRM_TEMP` | Shows motherboard power-circuit temperature. What you need: LibreHardwareMonitor with the correct VRM temperature selected. |
| `CPU_FAN` | Shows CPU fan percentage. What you need: LibreHardwareMonitor with the correct CPU fan selected. |
| `PUMP_RPM` | Shows pump percentage. What you need: LibreHardwareMonitor, set up with the matching pump reading selected. |
| `POWER_LIMIT` | Shows total system power. What you need: One total-power reading selected in HWiNFO or LibreHardwareMonitor. |
| `CPU_GPU_POWER` | Shows CPU plus GPU power. What you need: CPU power from HWiNFO or LibreHardwareMonitor, plus GPU power from the graphics driver, HWiNFO, or LibreHardwareMonitor. |
| `CHIPSET_TEMP` | Shows chipset temperature. What you need: LibreHardwareMonitor, set up with the matching sensor selected. |
| `MOTHERBOARD_TEMP` | Shows motherboard temperature. What you need: LibreHardwareMonitor, set up with the matching sensor selected. |
| `DISK_IO` | Shows total disk read and write rates. What you need: Built into Windows and LCDSirPlus; no extra software. |
| `DISK_IO_GRAPH` | Shows disk activity for 30 seconds. What you need: Built into Windows and LCDSirPlus; no extra software. |
| `RAM_DETAIL` | Shows used and total memory. What you need: Built into Windows and LCDSirPlus; no extra software. |
| `FPS_GRAPH` | Shows FPS for 30 seconds. What you need: PresentMon, included in the release packages. |
| `THERMALS` | Shows CPU and GPU temperatures. What you need: Both CPU and GPU temperature sources set up and current. |
| `CONNECTIONS` | Shows established IPv4 and IPv6 TCP connections only. What you need: Built into Windows and LCDSirPlus; no extra software. |
| `NET_HEALTH` | Shows ping, jitter, and packet loss. What you need: The optional network probe, enabled and configured separately. |
| `SYSTEM_BATTERY` | Shows AC, battery, and charging. What you need: Built into Windows and LCDSirPlus; no extra software. |
| `HARD_FAULTS` | Shows memory-to-disk pressure. What you need: Built into Windows and LCDSirPlus; no extra software. |
| `PROC_HANG` | Shows a hung-window target. With no target, including while disabled, the next eligible option appears temporarily or the slot shows CLEAR. What you need: Physical-button testing is pending; leave `hang_enabled 0`. |
| `CUSTOM_TEMP` | Shows a custom temperature reading with a configurable label and precision. What you need: HWiNFO, installed and set up with the matching temperature sensor and reading selected. |

## Show game FPS

The release packages include PresentMon, and FPS is enabled by default.

1. Keep `FPS_CURRENT` in a slot. The default `slot_1` already has it.
2. Start LCDSirPlus.
3. Start the game.
4. Press the second LCD button, or click the second preview slot, until current
   FPS appears.

Game selection is automatic. You do not maintain a game list.

The useful defaults are:

```text
presentmon_enabled      1
presentmon_target_mode  presenting
presentmon_deferred     1
presentmon_persist      0
```

`presentmon_deferred 1` temporarily skips any unavailable PresentMon option for
display without changing the stored choice. For example, with
`slot_2 FPS_CURRENT GPU_TEMP`, a closed game can make the slot show GPU
temperature; FPS returns when game data becomes available. `PROC_HANG` and
`DISCORD` are never temporary replacements. An all-unavailable list shows `CLEAR`.
Set `presentmon_deferred 0` to keep the selected inactive panel visible instead.

`presentmon_persist 0` is the normal game preference. When a valid NVIDIA App
game list is available, ordinary desktop apps are rejected. If that list is
unavailable, automatic fallback may still select another app. Set it to `1` to
allow desktop apps even when the game list is available. Under either persist
value, the selected executable filename and FPS may appear; old readings are
not preserved. If that exposure is not acceptable, set `presentmon_enabled 0`.
LCDSirPlus parses the catalog locally and read only, without logging its names or
paths. A stale false fingerprint flag is tolerated only when the record remains
noncreative, OPS-supported, nonmanual, and its safe full path exactly matches the
running executable.
Advanced details are in
[CONFIGURATION.md](CONFIGURATION.md#use-presentmon).

If Windows denies capture, add your Windows user to **Performance Log Users**,
then sign out and sign in. Run elevated only to diagnose access; elevation is
not the normal operating mode.

## Set up CPU temperature

Packaged LCDSirPlus builds include a local LibreHardwareMonitor collector.
Setup installs the official [PawnIO driver](https://pawnio.eu/) when absent;
portable users install the driver separately. The driver must be accessible
to the current Windows account. Some PawnIO configurations
restrict access to administrators. The installed sign-in task provides an
elevated thermal helper while leaving the dashboard at normal privileges for
Logitech G13 or G15 v1 access.
If access is unavailable, use the LibreHardwareMonitor desktop app with its
loopback web server, or configure [HWiNFO](https://www.hwinfo.com/).

Keep `lhm_mode auto` to prefer the web server and use the local collector if
it cannot read a sensor snapshot. Set `lhm_mode off` to skip the web server
and use the local collector only.

### Use HWiNFO

1. Download and install HWiNFO from its official site.
2. Start HWiNFO, select **Sensors-only**, and click **Start**.
3. In the Sensors window, click the settings gear.
4. On the **General** tab, enable **Shared Memory Support**, then click **OK**.
5. In Terminal opened in the LCDSirPlus executable folder, run:

   ```powershell
   .\LCDSirPlus.exe --list-hwinfo-sensors
   ```

6. Find the CPU package/control temperature you want. Output resembles:

   ```text
   sensor="CPU [#0]" reading="CPU (Tctl/Tdie)" type=Temperature value=60 unit="C"
   ```

7. Copy your exact, case-sensitive labels into the installed or portable
   settings file:

   ```text
   hwinfo_cpu_temp_sensor  "CPU [#0]"
   hwinfo_cpu_temp_reading "CPU (Tctl/Tdie)"
   ```

8. Save and validate.

To display any other HWiNFO temperature sensor—such as a motherboard
water-temperature header—add `CUSTOM_TEMP` to one of `slot_0` through `slot_3`
and set the custom pair, optional slot header label (up to 9 characters fit
without `...`), and decimal places (`0` or `1`):

```text
hwinfo_custom_temp_sensor  "ASUS EC"
hwinfo_custom_temp_reading "Water_In"
custom_temp_label          "WATER"
custom_temp_decimals       1
```

Both settings in each sensor/reading pair must be present together. HWiNFO64 Free shared-memory monitoring
has a 12-hour limit. For unattended use, use HWiNFO32 or an appropriately
licensed HWiNFO Pro. LCDSirPlus does not start or configure HWiNFO.

### Use LibreHardwareMonitor

1. Download a current official LibreHardwareMonitor release.
2. Extract it and start `LibreHardwareMonitor.exe`.
3. In its menu, select **Options > Remote Web Server > Run**.
4. Open `http://127.0.0.1:8085/data.json` in a browser on the same computer.
5. Keep these LCDSirPlus defaults:

   ```text
   lhm_mode auto
   lhm_url auto
   ```

6. Save and validate. Automatic CPU temperature selection may be enough.
7. If it selects the wrong temperature, copy the exact sensor path shown by
   `data.json`, for example:

   ```text
   lhm_cpu_temp_sensor /amdcpu/0/temperature/2
   ```

LCDSirPlus accepts only a local LibreHardwareMonitor address. It does not enable
the web server or request a firewall exception. Do not expose this server to
other computers. LCDSirPlus shows temperatures in Celsius even when
LibreHardwareMonitor uses Fahrenheit.

`CPU_CACHE_TEMP` and `CPU_FREQ_TEMP` are retired: no data source published them, so
a button slot naming either one is rejected with the normal unknown-option
diagnostic and the last valid configuration stays active.

## Connect devices and network data

`HEADSET_BATTERY` supports only documented SteelSeries Arctis/GameBuds wireless
USB receivers. Bluetooth-only and wired models are unsupported. SteelSeries GG
is not required. GameBuds shows the lower active-earbud battery, not the case.
See the exact receiver list in
[CONFIGURATION.md](CONFIGURATION.md#supported-steelseries-receivers).

`CONTROLLER_BATTERY` uses an XInput-compatible controller.
`controller_index -1` chooses the first connected controller. A wired
controller shows its wired state because XInput supplies no percentage.

`AUDIO` and `MIC_STATUS` use the current default Windows output and microphone
respectively. Either can work when the other device is unavailable.

Incoming and outgoing rates use physical adapter counters and send no probe traffic.
Ping, jitter, and packet loss use a separate optional probe. It is off by
default because it sends traffic. To enable it:

```text
network_probe_enabled     1
network_probe_method      auto
network_probe_target      1.1.1.1
network_probe_interval_ms 1000
network_probe_timeout_ms  1500
network_probe_window      30
```

The target must be an IP address, not a hostname. TCP can include a port.
For IPv4 `auto`, the probe reserves part of the timeout to try TCP if ping fails.
Explicit ICMP accepts IPv4 without a port. Safe mode sends no probe traffic.

## Understand PROVIDER_STATUS

`PROVIDER_STATUS` summarizes tracked data sources. A new setup can show `DOWN`
because Discord has no application ID and the hung-window action is disabled.
This is expected and is not necessarily a failure.

Setting `discord_enabled 0` or keeping `hang_enabled 0` does not remove those
two entries from the summary. Other intentionally unused sources can be turned
off, for example:

```text
headset_enabled       0
controller_enabled    0
audio_enabled         0
gpu_provider          off
presentmon_enabled    0
network_probe_enabled 0
```

Safe mode reports only its healthy safe-mode state, so the button option shows
`OK`. Add `PROVIDER_STATUS` to any slot if you want this summary; during normal
use, `DOWN` can reflect intentionally unused sources as described above.

When the hung-window feature is enabled (`hang_enabled 1`, test users only; keep
`hang_enabled 0` as noted below), a check cycle that could not evaluate its probes
replaces the `OK` label with the named cause `probe-indeterminate-<N>`. `N` is the
number of window checks that could not be evaluated during this update cycle; the
lost checks never become a hung target, so the row names the loss instead of
silently reading `OK`. The count reports only the checks the cycle lost: it says
nothing about whether a hung target was published, and the label shows only when
the slot has nothing more important to show.
The label never means a hung target, and it never means `DOWN`, which counts
unavailable data sources. The row shows only the highest-priority cause:
device state first, then `N DOWN`, then `probe-indeterminate-<N>`, then `OK`. In
a four-slot row the first three slots show `probe-...` and
the last shows `probe-i...`; the full cause `probe-indeterminate-<N>` is in the
normal log.

An inactive `PROC_HANG` selection temporarily shows the next
eligible option without changing the stored selection. If no eligible option is
available, the slot shows `CLEAR`.

## Connect Discord

**Never put the Discord client secret in settings, command arguments, or a text
file. Copy it only when needed and paste it only into the masked prompt below.
Never include it in logs, screenshots, issues, or chat.**

Discord display needs Discord Desktop and your own application:

1. Open the official
   [Discord Developer Portal](https://discord.com/developers/applications).
2. Select **New Application**, enter a name, and create it.
3. Open **General Information** and copy the numeric **Application ID**.
4. Put that public number in your settings:

   ```text
   discord_enabled   1
   discord_client_id 123456789012345678
   ```

5. Add the Discord account as an application tester if Discord requires tester
   access for the application.
6. In the Developer Portal, open **OAuth2 > General**. Under **Client Secret**,
   select **Reset Secret** if Discord requires it, then copy the displayed secret
   only for the masked prompt below. Do not save it in a text file.
7. Start Discord Desktop under the same Windows account and select the account
   you want to authorize.
8. Open Terminal in the folder containing `LCDSirPlus.exe`. The following
   masked workflow works in Windows PowerShell 5 and PowerShell 7:

   ```powershell
   $exe = ".\LCDSirPlus.exe"
   try {
       $secret = Read-Host 'Discord client secret' -AsSecureString
       $env:LCDSIRPLUS_DISCORD_CLIENT_SECRET = [System.Net.NetworkCredential]::new('', $secret).Password
       & $exe --discord-authorize
   } finally {
       Remove-Item Env:\LCDSIRPLUS_DISCORD_CLIENT_SECRET -ErrorAction SilentlyContinue
       $secret = $null
   }
   ```

9. Approve the prompt in Discord and join a voice channel. Choose how to show
   speakers in `lcdsirplus.txt`:

   - **Full screen:** Set `discord_fulldash 1`. No button slot is needed.
     Speaker names replace the dashboard while someone is talking. The
     dashboard comes back when the last displayed speaker stops.
   - **Compact pane:** Add `DISCORD` to a button slot and select it. The pane
     fits names to the slot, shows a `+N` count for omitted speakers, and can
     display the channel as its title. The compact pane can keep names visible
     briefly after someone stops speaking.

   If full-screen mode is off and no `DISCORD` pane is selected, monitoring
   stops and the optional DLL unloads.

Discord's **Public Client** switch does not remove the secret requirement for
this workflow. Windows protects the secret and access records for the current
Windows account. Authorize each Discord account separately.

### Disconnect Discord

1. Open Terminal in the folder containing `LCDSirPlus.exe`.
2. Set `$exe = ".\LCDSirPlus.exe"` as in step 8.
3. Remove the local credentials:

```powershell
& $exe --discord-clear-token
```

4. Revoke the application under Discord **User Settings > Authorized Apps**.

Local deletion and remote revocation are separate; do both after suspected
exposure.
If the local store is busy, let authorization finish or exit LCDSirPlus, then
retry local deletion. If removal reports that some records remain, correct
the reported file error and retry. Remote revocation is still separate.

## Use safe mode

LCDSirPlus does not classify ordinary readings into warnings. There is no alert,
threshold, episode, linger, flash, full-screen warning, acknowledgement step, or
bottleneck verdict to configure, and button 4 only cycles its own slot. The
`PROC_HANG` hung-window feature below is the single attention path, and it is
off by default in this release.

Start safe mode with:

```powershell
.\LCDSirPlus.exe --safe-mode
```

Safe mode limits the dashboard to the clock, built-in CPU load, memory, the
preview, and slot cycling. It disables every optional
dashboard data source, Discord dashboard access, network probes, startup
changes, and the destructive hung-window action. The explicit
`--discord-authorize` and `--discord-clear-token` commands remain available;
safe mode does not silently authorize or remove credentials.

Do not enable the hung-window action in this release. Its physical behavior has
not been release-tested, and there is no supported end-user test. It can
terminate a program and lose unsaved work. Keep `hang_enabled 0`.

When the action is enabled for a controlled test, a terminate attempt that reaches
the bounded completion timeout suppresses a repeated press on the same window: the
press is refused for identities whose last action on the current publish generation reached `wait-timeout`.
The window becomes pressable again when a new check cycle republishes it.

## Create diagnostics safely

Run from the executable folder:

```powershell
.\LCDSirPlus.exe --diagnostics
.\LCDSirPlus.exe --diagnostics --diagnostic-dir .\diagnostics
```

Diagnostics is a bounded offline summary, not a report of active provider
state. It ignores `--config` and does not start HID, optional providers,
Discord, network activity, or actions. The ZIP contains only `privacy.txt`,
`report.txt`, and `manifest.txt` and is capped at 1 MiB total and 128 KiB per
entry. It excludes raw logs, settings, credentials, Discord content and IDs,
process/window names, paths, network targets and addresses, environment values,
command lines, registry values, serial numbers, arbitrary directory listings,
and device paths. It records only the sizes and counts of known rotated logs,
not their contents.

Review the ZIP before sharing. Use the task-specific checks in this manual,
such as `--validate-config`, `--list-hwinfo-sensors`, or
`--hardware-discover`, to investigate a particular failure. Review the normal
log privately and separately; do not attach it without checking every line.

The normal log is `%LOCALAPPDATA%\LCDSirPlus\lcdsirplus.log`.

## Run command-line tools

```text
LCDSirPlus.exe [--config PATH] [COMMAND]
  (none)             Run the dashboard application
  --validate-config  Validate the configuration and exit
  --list-hwinfo-sensors  List usable HWiNFO sensor/reading labels and exit
  --preview          Run with the virtual preview forced on
  --hardware-test    Run the deterministic 10-step G13 or G15 v1 test sequence
  --hardware-discover  Inspect up to 256 HID interfaces for the first exact G13 or G15 v1 match
  --diagnostics      Write a bounded offline diagnostics ZIP and exit
  --discord-authorize  Authorize the active Discord Desktop account
  --discord-clear-token  Remove all LCDSirPlus Discord credentials
  --backend auto|sdk|hid|virtual  Hardware test: sdk=Logitech software, hid=direct USB
  --duration-secs N  Duration for timed test commands (1..3600 seconds)
  --safe-mode        Disable optional dashboard data sources and destructive actions
  --diagnostic-dir PATH  Log/diagnostic output directory
  --help, -h         Print command help
  --version, -v      Print version
```

Exit codes are `0` success, `1` operating failure, `2` invalid arguments or
settings, `3` hardware discovery, selection, or open refusal including
process-gate failures, `4` hardware-test step or shutdown failure, and `5`
another LCDSirPlus instance or single-instance check failure.

## Check a Logitech G13 or G15 v1

The preview verifies rendering without physical hardware. For a G13, first
check HID compatibility without writing:

```powershell
.\LCDSirPlus.exe --hardware-discover
```

Discovery checks at most 256 HID interfaces until the first exact G13 or G15 v1
match. It reports that candidate plus earlier rejection reasons, omits device paths,
performs no writes, and does not inspect competing processes.
Direct HID checks both exact `LCore.exe` and
`logi_lamparray_service.AMD64.exe` before open, after open, and before each
write. It additionally checks `LCore.exe` while idle; LampArray is not polled
while idle. Both processes must be absent, and direct HID fails closed if
process enumeration fails.

Prefer Logitech Gaming Software (LGS). Start it normally, leave
`logitech_backend auto`, and test its SDK connection with:

```powershell
.\LCDSirPlus.exe --hardware-test --backend sdk --duration-secs 60
```

Use direct access only if LGS is not suitable and `--hardware-discover` reports
a compatible interface. Exit LCDSirPlus and LGS normally. A direct test is
refused while `LCore.exe` or `logi_lamparray_service.AMD64.exe` is running, and
it is also refused if another LCDSirPlus process is already running.

If exact `logi_lamparray_service.AMD64.exe` is running, press **Win+R**, run
`services.msc`, and find only **Logitech LampArray Service**. Record its current
status and startup type, stop that exact service for the test, and do not change
its startup type. Do not stop the service when that exact process is not
running, and do not stop any other Logitech or G HUB service. Then run the timed
direct test:

```powershell
.\LCDSirPlus.exe --hardware-test --backend hid --duration-secs 60
```

After the test, restore the recorded prior service state and confirm its startup
type is unchanged.

Watch all ten steps and press all four LCD buttons. Command success means writes
completed; still inspect the physical image. Normal `logitech_backend auto`
selects the SDK when validated exact `LCore.exe` is present and otherwise tries
direct access. Explicit `sdk` and `hid` do not switch to one another.

Each stage takes two seconds. A run that ends before a stage finishes reports
failure. The virtual backend exercises the same sequence without acquiring a
device and normally logs to `lcdsirplus.virtual.log`.

## Fix common problems

### Settings do not load

Run `.\LCDSirPlus.exe --validate-config`. Fix the named key and line. A final
range or setting combination error can report line `0`. An invalid save leaves
the last valid settings active.

### Preview does not appear

Left-click the tray icon. Run `.\LCDSirPlus.exe --preview`, or set
`preview_mode always` and `start_minimized 0`. In `auto`, a working G13 or
G15 v1 normally hides the preview.

### G13 display disappears but LCDSirPlus keeps running

LCDSirPlus normally reconnects after a physical connection is lost. If a
previously working connection remains unavailable for 30 seconds while the G13
or G15 v1 is still identifiable, it can restart itself once, preserving its launch
arguments and configuration. A working connection requires a successful frame
write and connection poll; merely opening the SDK or showing the preview does
not qualify.

The replacement acquires and verifies the old process handle before the old
process shuts down. If it cannot acknowledge readiness within 10 seconds, the
old dashboard stays running and the restart allowance remains consumed. The
replacement waits for a normal exit and checks the connection for another
30 seconds. If it is still disconnected, it attempts one restart
of the trusted Logitech Gaming Software `LCore.exe` in the current Windows
session. It does not elevate, restart services, or perform another LCDSirPlus
restart. After a successful Logitech restart it wakes the existing backend to
retry immediately, then checks the connection for 30 seconds. This does not
reset the SDK circuit breaker. If connection recovery still fails, the preview
remains available.

Each action is recorded before it is attempted in
`%LOCALAPPDATA%\LCDSirPlus\connection-recovery.log`. This persistent log is
checked at startup and is not rotated or moved by `--diagnostic-dir`. Its
directory is created independently of any diagnostic-directory override;
failure to prepare or write the log disables automatic actions. Outcomes
and failures name the software involved. Both actions are one-shot: success,
failure, an interrupted recovery, and later application launches do not restore
the allowance. An unreadable, incomplete, or invalid log disables automatic
actions. To explicitly allow another sequence, exit LCDSirPlus and manually
archive this log before launching again; otherwise keep it intact.

This is not crash recovery. Initial connection failure, intentional virtual
mode, safe mode, SDK trust failures, and an absent or unidentifiable G13 or
G15 v1 do not initiate automatic restarts. A manual launch does not continue an interrupted
sequence. A timed-out SDK owner may leave the replacement's circuit breaker
open even after Logitech restarts; this is logged as failed recovery without
any additional restart.

### PresentMon shows no game data

The release packages place `PresentMon.exe` beside `LCDSirPlus.exe`. Confirm
that layout, start LCDSirPlus before the game, and select an FPS button option.
Set `presentmon_deferred 0` temporarily to keep the unavailable FPS panel
visible. If capture is denied, add your user to **Performance Log Users**, sign
out, and sign in; use elevation only to diagnose the access problem.

### CPU temperature is N/A or STALE

Repeat the HWiNFO or LibreHardwareMonitor setup above. Use your own exact HWiNFO
labels or LibreHardwareMonitor sensor path. Remember the HWiNFO64 Free 12-hour
limit. Do not trust a stale temperature.

### Discord speakers do not appear on the panel

Set `discord_fulldash 1` to show active speakers full-screen, or select
`DISCORD` in a button slot for the compact view. If the selected slot shows
`OFFLINE` or `AUTH`, confirm the Application ID, tester access, active-account
authorization, and voice channel. `PROVIDER_STATUS` shows an aggregate count.
Discord Desktop must run under the same Windows account. Never share credential
files.

## Update or uninstall

If upgrading an older copy, back up the settings, review retired options, and
validate the replacement config before updating. Follow **Migrate settings
before upgrading** in the [Configuration Reference](CONFIGURATION.md#migrate-settings-before-upgrading).

When an update is published, exit LCDSirPlus, verify the new setup checksum,
and run setup. Windows requires administrator approval. Any
administrator can upgrade the protected shared files in place. If setup cannot
verify the original startup-task owner as the account running setup, it leaves
the saved ownership details and startup task unchanged, even if the task option
is selected. When the owner upgrades or repairs with startup selected, Setup
replaces verified older tasks with one task named `LCDSirPlus` that runs with
highest privileges. Running the same
setup repairs installed files. Setup does not move
an existing installation. If setup reports a maintenance or startup-task error after copying
files, correct the reported problem and run setup again in the same folder.
For an older all-users installation registered in another protected folder under
`%ProgramFiles%`, Setup uses that registered folder for repair and does not move it.
To repair an older current-user installation, run the verified new Setup with
`/CURRENTUSER` from that account's normal desktop. The repaired installation's
**Modify** action selects this mode for future repairs. Setup requests
administrator approval, then repairs the registered user copy without elevated
file writes. It leaves PawnIO and the all-users startup task alone. Install a new
all-users copy only after uninstalling the older current-user installation for
that account.

Uninstall from Windows **Installed apps**. The uninstaller removes program
files, shortcuts, and its owned sign-in task. It preserves
`%LOCALAPPDATA%\LCDSirPlus`, including settings, logs, and Discord credentials.
Delete that folder only when its data is no longer needed. Revoke Discord access
separately.

### Recover missing or damaged uninstall details

Uninstall uses the owner recovery record if the uninstall details are missing.
If uninstall still refuses, sign in to the account that installed LCDSirPlus.
Run a verified copy of the updated setup and repair into the existing folder.
Setup checks the registered folder
and verifies any matching startup task before recreating the details. Then
retry uninstall, if needed.

All-users startup changes and uninstall still require trusted ownership details.
If an older installation has lost both its machine-wide owner recovery record
and owner file, program updates can continue. To recover ownership, ask the
installing administrator to restore
`installer\LCDSirPlus-Owner.txt` from a trusted backup of that exact installation,
then retry. If only the backup is missing, the installing administrator can
restore the record after verifying all three of these:

1. Confirm the install folder from `InstallLocation` in the machine-wide
   uninstall registration (the `HKLM` entry for LCDSirPlus, whose key ends in
   `{EEC8142F-9507-4D89-AF3F-D6BDD0804E5E}_is1`).
2. Trusted installation records identify the original Windows account. Use
   `whoami /user` from that account to confirm its SID.
3. In the Task Scheduler Library, check `LCDSirPlus`. Older installers used
   `LCDSirPlus_EEC8142F-9507-4D89-AF3F-D6BDD0804E5E_Startup_<SID>` instead. An
    owned task must have exactly one trigger and one action: run at that account's
    sign-in with highest privileges (older versions used ordinary privileges),
    start the registered `LCDSirPlus.exe` with `--thermal-sign-in` (older versions
    used no arguments), and use its installation folder as the working directory. In the
   task XML, confirm `Source` is `LCDSirPlus {EEC8142F-9507-4D89-AF3F-D6BDD0804E5E}`
   and `Description` is `LCDSirPlus interactive startup task`. Stop if a task with
   that name differs.

Save `installer\LCDSirPlus-Owner.txt` under that installation folder as three
ASCII lines with Windows line endings and a final newline:
`LCDSirPlus installer owner v1` on the first line, the verified SID on the second,
and the exact verified task name on the third. Leave the third line empty only
if you confirmed the named task is absent. Rerun verified setup so it can check
the task and create the recovery record. If you cannot
verify the original account or task, stop and ask the administrator who installed
it. Do not remove tasks or guess at ownership.

For portable removal, set `start_at_login 0`, run that exact portable copy once,
exit it, then remove its folder.
