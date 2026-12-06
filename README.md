# LCDSirPlus

**Turn your Logitech G13 into a live dashboard for your PC and games.**

Glance at frame times, temperatures, or your headset battery without switching
away from your game. Use the four buttons under the G13 screen to cycle through
the readings you care about. No G13 but want to see what it does? The desktop preview shows the same
dashboard and lets you click through the readings without stealing keyboard focus.

Designed as a replacement to LCDSirReal for newer hardware, this project rebuilds its core and capabilities from the ground up.  It maintains the same display and configuration capabilities, allowing previous users of LCDSirReal to easily switch over without learning an entirely new tool.  

[Downloads](https://github.com/InsecurePassword/LCDSirPlus/releases) · [Full user manual](docs/INSTRUCTION-MANUAL.md) · [Display options](modules.md)

## What you can put on the screen

- **Game performance:** Live FPS, 1% and 0.1% lows, frame-time graphs, session time, and stutter counts.  FPS tracking uses PresentMon, included in the package.
- **PC monitoring:** CPU and GPU load, RAM and video memory, disk activity, temperatures, power, and other readings.  See what's happening in real time without cluttering your monitor, or use 30-second graphs to see what just changed.
- **Network and audio:** Upload and download rates, optional ping, jitter and packet loss, plus volume and microphone mute status.
- **Battery and voice chat:** Battery status for supported SteelSeries Arctis and GameBuds wireless receivers and Xbox-compatible controllers.  Connect Discord to see who's talking in your voice channel.

## Get started

LCDSirPlus runs on **Windows 11 x64**. For the physical G13 display, connect
the G13 and run **Logitech Gaming Software** for the recommended connection.
The preview works without either.

1. Get a build from [GitHub Releases](https://github.com/InsecurePassword/LCDSirPlus/releases).
   Run the installer and open **LCDSirPlus** from Start, or extract the portable
   ZIP and double-click `LCDSirPlus.exe`.
2. Click the LCDSirPlus tray icon to show or hide the preview. The preview opens
   automatically by default if no G13 is connected.
3. Basic readings such as CPU load, RAM, disk activity, and network traffic need
   no extra setup. Native GPU readings use an NVIDIA or AMD driver. CPU
   temperature needs HWiNFO or LibreHardwareMonitor, and some power and cooling
   readings need sensor setup. Discord voice needs Discord Desktop and your own
   authorized Discord application. The [manual](docs/INSTRUCTION-MANUAL.md)
   walks through those setups.

## Make it yours

Open `lcdsirplus.txt` in Notepad. For an installed copy, press **Win+R** and
open `%LOCALAPPDATA%\LCDSirPlus\Config`. For a portable copy, the file is next
to `LCDSirPlus.exe`.

Pick a main layout and replace the existing `slot_0` through `slot_3` lines
with the readings you want. Here's a starting point for gaming:

```text
main_display 2
slot_0 FPS_CURRENT FRAME_TIME FPS_1LOW
slot_1 CPU_LOAD CPU_TEMP GPU_TEMP
slot_2 HEADSET_BATTERY CONTROLLER_BATTERY MIC_STATUS
slot_3 NET_GRAPH DISK_IO_GRAPH CLOCK
```

Layout `2` shows CPU/RAM, GPU/video memory, and network traffic together. Each
slot cycles through its list in order: press the matching G13 button or
left-click the slot in the preview. Right-click the preview slot to go back.
Save the file and valid changes take effect while LCDSirPlus is running.
If a reading shows `N/A`, check its requirements in the
[display option guide](modules.md).

More advanced configuration options are available in the [Configuration reference](docs/CONFIGURATION.md)

## Display options

Multiple top row display options are available:

- CPU/RAM/GPU/VRAM (option 1)
- CPU/RAM/NET_IN/NET_OUT/GPU/VRAM (option 2)
- CPU/RAM/NET_IN/NET (option 3 - the original LCDSirReal display configuration)

CPU bar has support for multi-CCD processors, giving you a visual split between your Freq CCD and your Cache CCD for 9950x3d users.

<!-- lcdsirplus-preview:classic sha256=1c7f3c657bfd1410c324be1d82df4fccaced7956d58a0812a1e709f35c7baddf -->
Option 1: CPU/RAM/GPU/VRAM with dual-CCD bars.

![Option 1 preview](data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAKAAAAArCAAAAADa09zqAAABq0lEQVR42u1Yiw7DIAjk/3/6tvRhDyqKj2ammcvSRgmeJ14REQDqv7Xv43zX/Uhj2w9719Ynh01bw+HSTqXeD+fXFPuAHj17IEiA7K+rIa0xTUbumQ1iEdcSzjHF7OkhPS8aRhlUvIBYURzSfDAcegz2Arx2psSgiUH/nbaY41CGGKxNu3bD4m36ehfnMwdwKn+DdO+HhQ5OG0BnP9jhBAZhpWkU4M3hYAwq6ZkGcCqDVvSnMNgDsBCDIpxgTIjB9FFc/RQvr4MvF+o8wNEtVhnxUGRAyUzIZywXo6R0FsCozxBAyp5nMhjy2cSgPMCgLAjQXgeGAS5/ilfXwbek/PiRXf4SmGoLpdxW7N2+wy4dUnvflLpShHJbiCpOtNoRIOFKQeFCzNWgSm6bfBHvrFwBO7NpIYBUM6rktsyM6vErKdauh0HiqZLbkq/bxFE7jsFcBekBfcOv9PIPsAFI9pIMp2gGGbTDXSazQswyEwF4qw77dkV/PCHfq1FiMFc6fJRBBugJcb4iW2DGWWTWDgW7bDnej9IrqQsyKDJmpwrQ6QPkhuBfZl4I8AM0fi5RRCu9RAAAAABJRU5ErkJggg==)

<!-- lcdsirplus-preview:thirds sha256=79cb79cfefb49243d42db490027d0f8b33e0dc0f64c1194fa2e090e2982cc223 -->
Option 2: CPU/RAM, GPU/VRAM, and network thirds.

![Option 2 preview](data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAKAAAAArCAAAAADa09zqAAABwUlEQVR42u1YAZKDMAjk/5/e61gTFwwR8Ox5HeN0dCIh64ZsCSIA1G9pr1t71v3o75YL766lT1abXMPq0k6lnlfn2xTvF/pt64GgA7JXqaF/Y5+M3DMbxCK2T2jvFLPNQ79vNJxlUPECYkVxSPPBcOgxWAW4rcyMQROD/jMtMcehnGLwaNp7N9y81ePmI4OqfJYGVmZqkb8FeoTiVZ7B6nyISolT0/fEFkcOIKz+RAAqQUoCzDKo9OUTAKUCUD4DsK8YsjEowllEMAaRB3j7XfyvdPAR6sISq4w46LvLjDtwuPVhhTMoM2B9TwCcDRxvfbvtYwApe04z6A78TYAqK64wKDcEaHP+K2PwEeqTOvgtKT/+yG58CBwkG/vkW+zZvmDXN6k9b7ofAFPrmCTfdL4nnyk7AiRcKZgciLkadJB8d1/EOytXwM4sWggg1YwOkm9mRvX4lRRrV2FQnHx3n3yTr93EUTuOwVEF6QIVu3oXPwBPA4SMy6VwimaQk3bYyyQmpz5EAe6qw77d1B9PCATKyXBKh5cyyAA9IR5XZCfMOB85tMPEbliO96MUQAygV6DN2qkCdP8DChYeHpn5CoA/WNgbVnFKo7MAAAAASUVORK5CYII=)

<!-- lcdsirplus-preview:network sha256=9061522320b31147acf2dd3e1374a111c2a93d8ffed8c6ba91ebb7a7588c52ee -->
Option 3: CPU/RAM and network, the original LCDSirReal layout.

![Option 3 preview](data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAKAAAAArCAAAAADa09zqAAABqklEQVR42u1YAQ7DIAjk/5++LV2rh4pVZJlL6rK0sQTPE/FEBID6H+39uN51P9K344dP19Enp81cw+myHEq9n87zEJ8P+uvVA0ECVP5cDWmOaTByz2wQi8hTuL4pZi8P6ZlpWGVQ8QJiRXFI46Hg0GLQCzCvTI/BIgbtd1pijkNZYvBu2L0bNm/h892az3uALv7Agb7Cds4HVbRTIplZNhRuYwACAl5tOpX8ACMZBB8NUQBF9mVQkBN2ZAy2zi8fwO138V/lwSdRO5ZYKeKlyGgnalGaER4txjsvAGCRZpRedAEk9RwGEJEAlSrekcFogOUdhe4xLoBPon4k/xQz+DLTOUfAEj5U5dB3e4dd2qSWAu9sxFvxTfd78jllR4AM/dhgUKS5G2vxnXwR75y5BuyKRRsCSDWjG/HNzKgeu5JS2nkYFCOh1uKbfFUDj9pxDDYVeHx+w6/y5QNwAkizXAqjaAZZtEOdJtGRFRgFWFWHbbuuPx4w76POJoFROvwqg+qiYCTidkW2w4wxyaYdOnbNcrwdpVnUDTIosmanCtDpAJpWtk+a+WOALw66ta3Q4GsXAAAAAElFTkSuQmCC)


## Help and documentation

[Full user manual](docs/INSTRUCTION-MANUAL.md) · [PDF manual](docs/LCDSirPlus-Instruction-Manual.pdf) · [Configuration reference](docs/CONFIGURATION.md) · [Release notes](RELEASE-NOTES.md)

LCDSirPlus is open source under the [MIT license](LICENSE).
