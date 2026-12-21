# LCDSirPlus 0.4.1 Release Notes

## Release status

LCDSirPlus 0.4.1 is available as an unsigned installer and portable ZIP for
Windows 11 x64. Multi-account installer lifecycle and sustained hardware
measurements are still pending.

## Deltas

- Adds the `CUSTOM_TEMP` button module. It shows one configured HWiNFO64
  temperature reading in a button slot. `hwinfo_custom_temp_sensor` and
  `hwinfo_custom_temp_reading` choose the sensor and reading;
  `custom_temp_label` (default `CUSTOM`) and `custom_temp_decimals` (0 or 1)
  shape the display.
- Fixes the instruction manual PDF so its step lists print their numbering
  instead of restarting at 1 after each code block.
- Includes review-driven cleanups from the CUSTOM_TEMP review and a build fix
  that keeps the zero-warning clippy gate passing for large enum variants.
- Adds direct-HID support for the Logitech G15 v1 LCD (046d:c222) alongside
  the G13; the G15's left-most round button is not mapped - its four soft
  buttons fill the four slots.

## Migration

- Update and repair preserve installed settings as written. CUSTOM_TEMP adds
  new options; existing profiles are unchanged. Before upgrading an older
  copy, follow [Migrate settings before upgrading](docs/CONFIGURATION.md#migrate-settings-before-upgrading).

See [CONFIGURATION.md](docs/CONFIGURATION.md) for configuration syntax and
accepted values.

## Update or remove

To update to 0.4.1, exit LCDSirPlus, verify the setup checksum, and run setup in
the same current-user or all-users scope. Running the same setup
repairs installed files. Remove an opposite-scope installation owned by the
same Windows account before changing scope.

Uninstall from Windows **Installed apps**. It removes installed files,
shortcuts, and its owned sign-in task but preserves configuration, logs, and
Discord credentials under `%LOCALAPPDATA%\LCDSirPlus`. Remove that folder only
when its data is no longer needed, and revoke Discord access separately.

For a portable copy, set `start_at_login 0`, run that exact copy once, exit it,
and then remove its folder.

## Known limitations

- Windows 11 x64 is required. A G13 or G15 v1 is required only for physical
  display and button use.
- The LCDSirPlus packages are unsigned. Included PresentMon content has
  its own Intel signature.
- PresentMon capture can require **Performance Log Users** membership followed
  by sign-out and sign-in. Elevation is for diagnosis only.
- HWiNFO and LibreHardwareMonitor are not package contents. HWiNFO64
  Free shared-memory monitoring has a 12-hour limit; LibreHardwareMonitor must
  be started and configured locally by the user.
- Only documented SteelSeries Arctis/GameBuds wireless USB receivers are
  supported; Bluetooth-only and wired models are not.
- The destructive hung-window action can lose unsaved work. Its physical
  behavior has not completed release testing, and no end-user test is supported.
