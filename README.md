<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/logo-on-dark.svg">
    <img src="assets/logo/logo-on-light.svg" height="64" alt="Livenest">
  </picture>
</p>

<p align="center"><b>Get a PC ready to be a streaming or playout machine, one setting at a time.</b><br>
Livenest shows the current value of each setting, changes only the ones you pick, writes down the old value first, and can put it back.</p>

<p align="center">
  <a href="https://kajisho5.github.io/Livenest/"><b>Website</b></a> ·
  <a href="docs/design.ja.md"><b>Design document</b> (Japanese)</a> ·
  <a href="ROADMAP.md">Roadmap (Japanese)</a> ·
  <a href="items/windows/">Windows items</a> ·
  <a href="items/macos/">macOS items</a> ·
  <a href="docs/design/screens/">Screen mock-ups</a> ·
  <a href="docs/ja/README.md">日本語</a>
</p>

<p align="center">
  <a href="https://github.com/kajisho5/Livenest/actions/workflows/verify-windows-items.yml"><img alt="Windows item definitions checked on GitHub Actions" src="https://github.com/kajisho5/Livenest/actions/workflows/verify-windows-items.yml/badge.svg?branch=main"></a>
</p>

> **Status: version 0.7.0 is out as a pre-release. On Windows it changes only the settings you choose, and can put them back. On macOS it reads the settings and changes nothing. It has not been tried on a real PC or Mac yet.**
> The design document, the look and the logo were approved on 2026-12-04. Version 0.7.0 reads the settings of this PC, shows which ones are not set for streaming, and on Windows changes the ones you choose after writing down their previous values, and puts them back from the record. On macOS it reads the power settings without administrator rights and shows the steps to change them by hand. It also writes a report of the settings as HTML or JSON. The Mac app is signed with a Developer ID and notarized by Apple. Download it from [Releases](https://github.com/kajisho5/Livenest/releases).

![Design mock-up of the Livenest window: a list of eight settings joined by one line. Three are marked amber as not set for streaming, and two with a dashed ring are set by hand](docs/design/screens/N1-Before.png)

<p align="center"><sub>A design mock-up, not a screenshot. In version 0.7.0 the switches are off at first, and only the items you turn on are changed. The picture shows 8 of the 26 Windows items listed below, under the names in their definitions. The values are samples.</sub></p>

## What it does

This is the scope of the first version, as written in the [design document](docs/design.ja.md):

- Show a list of settings with the current value, the value suited to streaming, and a state mark for each.
- Let you pick settings one by one, or start from a set for a role: streaming PC, video playout PC or audio playout PC. Choosing a set changes nothing by itself.
- Change the settings you picked, after writing the old values to a record.
- Put settings back from that record, a whole run at once. (The design also allows putting back one setting at a time; the app cannot do that yet.)
- Show steps for settings that cannot be changed automatically, so that you can do them by hand.
- Export a report: PC name, OS version, each setting's value, and when it was changed.
- English and Japanese.

It is meant for a new PC before it goes on site, for a PC already in use that is missing a few settings, for a rented or borrowed PC that must be returned as it was, and for checking after a large OS update.

## Why

Livecanary watches and Livecarrier sends. Livenest's part is to prepare a PC on which that work runs steadily. It also works alone, without the other two.

The design is built to avoid two things: "charm" settings that nobody can give a source for, and changes that leave a PC awkward to use with no way back. So every item names an official source and the date it was read, nothing changes unless you choose it, and every automatic change can be undone.

## What it will never do

These are rules of the project.

- **It changes only what you chose.** Starting the app or looking at the list changes nothing.
- **It writes the old value down first.** If the record cannot be written, that setting is not changed.
- **It does not automate what cannot be undone.** Such settings are shown as steps to do by hand.
- **It does not guess.** A value was either read or not read. A value that could not be read is never shown as "set".
- **No item without a source.** Every item needs an official URL and the date it was checked, and its wording stays within what that source says. There is no hidden "optimise everything".
- **It does not talk to the network.** Nothing about the PC is sent anywhere. No usage data, no update checks.
- **Administrator rights only at the moment of a change.** Looking never asks for them.
- **Nothing outside the items.** It does not install or remove apps or drivers, reinstall the OS, create accounts, or change BIOS/UEFI settings.

## Where it stands

Checked against [`ROADMAP.md`](ROADMAP.md), the issue list and the verification records on 2026-12-04.

| | |
|---|---|
| Approved | Design document, screen mock-ups, design rules ([`DESIGN.md`](DESIGN.md)), logo |
| Done | Windows items checked and written as definitions ([#1](https://github.com/kajisho5/Livenest/issues/1)). macOS items checked and written as definitions ([#2](https://github.com/kajisho5/Livenest/issues/2)). How to ask for administrator rights on Windows, decided with a prototype; the check on a real PC remains ([#3](https://github.com/kajisho5/Livenest/issues/3)). The base of the application: an empty window that builds and starts on Windows and macOS, automatic checks, automatic releases ([#4](https://github.com/kajisho5/Livenest/issues/4)). In the core, loading the item definitions and refusing any that break the rules ([#5](https://github.com/kajisho5/Livenest/issues/5)). In the core, comparing a value that was read with the value suited to streaming, and deciding the state ([#6](https://github.com/kajisho5/Livenest/issues/6)). Reading the current values on Windows ([#7](https://github.com/kajisho5/Livenest/issues/7)). A window that shows the list of items and their current values on Windows, and changes nothing ([#8](https://github.com/kajisho5/Livenest/issues/8)). In the core, the change plan, the record and the plan to put values back. The core writes the previous value to the record before each change, and never overwrites a value that someone else changed ([#9](https://github.com/kajisho5/Livenest/issues/9)). Writing values on Windows. Settings for the whole PC are changed by a small separate program that has administrator rights only for that change and refuses any plan outside the item definitions ([#10](https://github.com/kajisho5/Livenest/issues/10)). On Windows, the screens to choose items, confirm, change them, see the record and put changes back. Nothing is selected at first, and a value that someone changed after Livenest is put back only when you turn it on ([#11](https://github.com/kajisho5/Livenest/issues/11)). Steps for the items set by hand, and choosing a use (streaming, video playback, audio playback). Choosing a use only turns switches on; it changes nothing, and each switch can be turned off ([#12](https://github.com/kajisho5/Livenest/issues/12)). Reading the current values on macOS, without administrator rights. On macOS Livenest only looks; the settings that need administrator rights are set by hand for now ([#13](https://github.com/kajisho5/Livenest/issues/13)). Exporting a report as HTML or JSON ([#14](https://github.com/kajisho5/Livenest/issues/14)). |
| In progress | Distribution ([#16](https://github.com/kajisho5/Livenest/issues/16)): from version 0.4.0 the Mac app is signed with a Developer ID certificate and notarized by Apple, on GitHub Actions. Signing on Windows and the manual are not done yet. |
| Not started | Tests on real PCs ([#15](https://github.com/kajisho5/Livenest/issues/15)) |

Planned versions:

| Version | Contents |
|---|---|
| 0.1.0 | Windows, look only. Nothing is changed. |
| 0.2.0 | Windows: change, record and put back |
| 0.3.0 | Mac |
| 0.4.0 | Reports (HTML and JSON), and a Mac app signed and notarized by Apple |
| 0.4.1 | Bug fixes: the power plan and the other power settings changed together, and values that move while Windows asks for administrator rights |
| 0.4.2 | Fixes from a review: the Windows app installs into Program Files for everyone, Livenest stops when the record cannot be written, item texts that said more than their sources, and keyboard and screen-reader use |
| 0.4.3 | A power setting is put back only while the power plan it was changed in is active. The record now says which plan was changed |
| 0.5.0 | On Windows, the list shows when a setting changed again after Livenest changed it |
| 0.6.0 | Three Windows services that can be turned off (Print Spooler, Windows Search, Connected User Experiences and Telemetry), and the output RGB range (Full or Limited) as a by-hand item |
| 0.7.0 | Putting back one setting at a time: on the screen before putting back, turn off the settings to leave as they are |
| 1.0.0 | After tests on real PCs. Raised by hand. |

### The Windows items so far

[`items/windows/`](items/windows/) holds 26 definitions for Windows 11 (build 22000 or later). Each is a JSON file with the reason, the official sources, how the value is read, and how it is changed and put back.

| Kind | Items |
|---|---|
| Changed automatically (10) | High performance power plan; never sleep, never turn off the display, never power down the disk (plugged in); USB selective suspend off (plugged in); fast startup off; screen saver off; the Print Spooler, Windows Search and Connected User Experiences and Telemetry services set to Disabled |
| Value is read, change is by hand (6) | Hibernation; automatic sign-in; time synchronisation; and, for each device, audio enhancements, network adapter power saving, display scale |
| Steps only; Livenest cannot check these (10) | Audio exclusive mode (two items); communications volume; USB hub power saving; Windows Update active hours and pause; Do not disturb; welcome experience; tips; output RGB range (Full or Limited) matched to the display |

Twelve more candidates were looked at and left out. The reason for each one is in the record.

### The macOS items so far

[`items/macos/`](items/macos/) holds 11 definitions for macOS 15 (Sequoia) and macOS 26 (Tahoe). None of them is changed automatically: the power settings need administrator rights to change, and on macOS such settings are by-hand items for now.

| Kind | Items |
|---|---|
| Changed automatically (0) | None |
| Value is read, change is by hand (5) | Never sleep, never turn off the display, never put hard disks to sleep (on wall power); start up automatically after a power failure; Power Nap off |
| Steps only; Livenest cannot check these (6) | Do Not Disturb Focus; notifications while mirroring or sharing the display; screen saver (macOS 15 only); automatic login; set date and time automatically; install macOS updates automatically |

Three more candidates were looked at and left out. The reason for each one is in the record.

### What was checked, and what was not

From [`docs/verification/windows-items.md`](docs/verification/windows-items.md), [`docs/verification/macos-items.md`](docs/verification/macos-items.md) and [`docs/verification/elevation.md`](docs/verification/elevation.md):

- The Windows items were run on two disposable virtual machines on GitHub Actions: Windows 11 Enterprise (ARM64) and Windows Server 2025.
- All 7 automatic items were changed, read, put back and read again there, and the values returned to where they started.
- Reading works without administrator rights, except for network adapter power saving.
- The method for asking for administrator rights was tried with a prototype on Windows Server 2025, against a test registry key only.
- The macOS items were run on four disposable virtual Macs on GitHub Actions: macOS 15 and macOS 26, each on Apple silicon and on Intel.
- The 5 macOS power values were read there without administrator rights. Start-up after a power failure exists only on the Intel machines and Power Nap only on the Apple silicon ones; where a setting is missing, the item reads as "does not apply".
- The command in each macOS by-hand step (`sudo pmset …`) was run there, read back and put back. After the Power Nap command one extra line (`SleepServices`) stays in the output of `pmset`; the step says so.
- The application itself read all 11 macOS items on the same four virtual Macs, with the same values as the checks by hand ([`docs/verification/macos-read/`](docs/verification/macos-read/)).

Not checked:

- **Any real PC or Mac.** No x64 Windows 11 desktop or laptop, no Japanese-language Windows. (Windows 10 is not supported: every Windows item needs Windows 11, build 22000 or later.) No real Mac, no Mac with a battery, no Japanese-language macOS.
- **macOS 27.** GitHub Actions has no macOS 27 machine. The macOS items cover macOS 15 to 26; outside that range Livenest will show "unknown".
- **Anything that needs hardware.** The virtual machines had no audio devices and no USB devices, so audio enhancements have never been read from a real device.
- The steps and on-screen wording of the by-hand items. Nobody has opened those screens to confirm them.
- The Windows permission prompt (UAC) itself. It does not appear on the test machines, so a person declining it has not been observed.
- Settings managed by a company domain or MDM. Only a local group policy was tried on Windows, and nothing on macOS.
- Whether these settings make a stream more stable in practice. The items say only what their sources say.

## How it works

This section follows the design document.

- **Platforms:** Windows first, then macOS. Tauri 2 with a Rust core and a React window.
- **Looking:** each item is read as "read (value)", "could not read (reason)" or "does not apply to this OS", then compared with the value suited to streaming.
- **Changing:** for each item, read again, write the old value to the record, change, then read back to confirm. If one item fails the others continue, and the failure is shown with its reason. If the record cannot be written, Livenest stops there and changes none of the remaining items.
- **The record** is append-only. If it is damaged, the "put back" action is not offered.
- **Putting back:** if the current value is no longer the one Livenest set, it asks before overwriting.
- **Administrator rights on Windows:** the app runs with ordinary rights. A small separate program does the changes, runs only after you confirm, and refuses any plan that is not made of defined items and defined values.
- **macOS:** for now, settings that need administrator rights will be by-hand items. The method Apple recommends needs code signing. The Mac app is now signed, but the method has not been tried.

## The family

Three small tools for the streaming PC. Each one works alone.

| | | |
|---|---|---|
| [Livecanary](https://github.com/kajisho5/Livecanary) | Watches the streaming PC and warns early | Available as pre-release builds for Windows and macOS. The newest is [0.4.0](https://github.com/kajisho5/Livecanary/releases/tag/v0.4.0) (2026-12-04). |
| [Livecarrier](https://github.com/kajisho5/Livecarrier) | Sends the stream | Design approved, not built |
| **Livenest** | Prepares the PC | Design approved, being built. Pre-releases for Windows and macOS |

## Licence

[MIT](LICENSE)

---

Made by SEVENTHWELL. Livenest is not affiliated with Microsoft or Apple.
