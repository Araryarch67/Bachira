<p align="center"><img src="data/bachira.svg" width="110" alt=""></p>
<h1 align="center">Bachira</h1>
<p align="center">A Roblox launcher for Linux with a clearer picture.<br>What Corestrap (formerly Bloxstrap) is on Windows, on top of <a href="https://sober.vinegarhq.org">Sober</a>.</p>

![The Picture page, before and after](docs/picture.png)

## A clearer picture

Roblox draws larger than your screen, up to twice as large, and Bachira makes the result finer again. A shader then sharpens lines, brings out shapes and wakes up pale colors. You see before and after beside each other while you move the sliders.

This happens in [gamescope](https://github.com/ValveSoftware/gamescope), a frame around the game. Nothing is loaded into Roblox and none of its memory is read or changed. MangoHud runs in that frame too.

On a laptop with two graphics cards the game runs on the fast one and the frame on the one your screen hangs on. That is on purpose: a frame on the other card can take the whole desktop down.

Four presets to start with: Light, Natural, Clear and Monster.

## What else it does

- **Gets Roblox for you**: installs Sober from Flathub and opens it, so that it can fetch Roblox. Signing in happens in Roblox itself.
- **MangoHud**: frame rate, temperatures and load on the picture, from one number to everything.
- **Low latency**: a steady pace below what the card can do, so no picture waits in line. This is not NVIDIA Reflex, which a game has to bring itself.
- **Sound**: speakers and microphone of its own for Roblox.
- **Activity**: which server you are on, a notification when you join, invite links, earlier servers and a way back to them.
- **Mods**: any installed font, the pointer of your desktop, the pointers of 2006 and 2013, other emoji, the old avatar editor, sounds, and packs as .zip. What Bachira puts in place it can also take away again.
- **Flags**: an editor with search, JSON in and out, and one switch for all.
- **Starting**: Play on roblox.com opens Bachira when you want that, four start windows with your own title, icon and background, and programs that start together with Roblox.
- **Upkeep**: keeps Sober up to date after a game, fetches Roblox anew, opens Roblox Studio (through Vinegar), writes a report without private data.

## Compared with Corestrap

| Corestrap | Bachira |
| --- | --- |
| Fast flag presets and editor | Yes, for the flags on [Roblox's allowlist](https://devforum.roblox.com/t/allowlist-for-local-client-configuration-via-fast-flags/3966569). Others do nothing and are left out |
| Font, pointer, emoji, old avatar editor, mods folder | Yes |
| Old character sounds | There, but not certain to be heard: Sober runs Roblox for Android, which brings no sound files of its own |
| Activity, server place, history, invite links | Yes |
| Discord | Done by Sober, switched in Bachira |
| Start window styles, title, icon | Four styles with your own title, icon and background. No themes written in XML |
| Custom integrations | Yes |
| Confirming, reinstalling, reports | Yes |
| Roblox Studio | Through Vinegar |
| Launching games from shortcuts | Links from roblox.com. Games are chosen in Roblox |
| Many languages | English only so far |
| Direct3D, exclusive fullscreen, Windows compatibility | Do not exist on Linux |
| Analytics | None |

## Install

You need Python 3.11 or newer, PySide6, gamescope and flatpak. On Arch:

```bash
sudo pacman -S pyside6 gamescope flatpak
```

`mangohud` is optional, for the numbers on the picture. Then:

```bash
git clone https://github.com/Araryarch67/Bachira && cd Bachira && ./install.sh
```

It installs for your user only. `./install.sh --remove` takes it away again and leaves Sober and Roblox as they are.

## In a terminal

```
bachira play                 opens Roblox
bachira preset monster       light, natural, clear or monster
bachira --help
```

## Private by default

No login is read, nothing is collected. Names and pictures of the games you played are asked from Roblox without your account. The place of a server (ipinfo.io) is only asked when you turn that on.

## Working on it

`bachira/core` knows no window: one file for each subject. `bachira/bridge.py` connects it to the window in `bachira/qml`. The tests need no internet, no Sober and no screen:

```bash
python3 tests/test_all.py
```

After a change in `data/preview.frag`, build it with the command in its first line.

GPL-3.0. Not affiliated with Roblox, VinegarHQ or Corestrap.
