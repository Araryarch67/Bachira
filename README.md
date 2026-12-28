<p align="center"><img src="data/bachira.svg" width="110" alt=""></p>
<h1 align="center">Bachira</h1>
<p align="center">A Corestrap alternative for Linux.<br>Flags, mods, activity, MangoHud and more for Roblox, on top of <a href="https://sober.vinegarhq.org">Sober</a>.</p>

![The Play page](docs/play.png)

## What it does

- **Gets Roblox for you**: installs Sober from Flathub and opens it, so that it can fetch Roblox. Signing in happens in Roblox itself.
- **MangoHud**: frame rate, temperatures and load on the picture, from one number to everything.
- **Low latency**: a steady pace below what the card can do, so no picture waits in line. This is not NVIDIA Reflex, which a game has to bring itself.
- **Checkup**: finds the usual reasons why Roblox is slow or does not start in Sober, such as an NVIDIA driver Flatpak does not have yet or a missing permission, and mends them with one button.
- **Earlier versions**: goes back to an earlier Sober when the newest one does not work for you.
- **Sound**: speakers, microphone and volume of its own for Roblox. On Hyprland it can also get quiet while another window is in front.
- **Full power**: the performance mode of your computer and a screen that stays on, only while Roblox runs.
- **Setups**: speed, MangoHud and flags under one name, changed in one click and handed on as a file.
- **Trouble at Roblox**: says so on the Play page, so you do not search for it on your computer.
- **Activity**: which server you are on, a notification when you join, invite links, earlier servers and a way back to them, and how long you played.
- **Mods**: any installed font, the pointer of your desktop, the pointers of 2006 and 2013, other emoji, the old avatar editor, sounds, and packs as .zip. What Bachira puts in place it can also take away again.
- **Flags**: an editor with search, JSON in and out, and one switch for all.
- **Starting**: Play on roblox.com opens Bachira when you want that, four start windows with your own title, icon and background, and programs that start together with Roblox.
- **Upkeep**: keeps Sober up to date after a game, fetches Roblox anew, writes a report without private data.
- **Roblox Studio**: gets it and opens it through [Vinegar](https://vinegarhq.org), with the settings that matter, and connects AI programs to it by MCP.
- **Quality**: textures, smooth edges, detail far away and light in one click or one by one. On Hyprland also sharper lines, drawn by the desktop and not in the game.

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
| Roblox Studio | Through Vinegar, with a page of its own |
| Launching games from shortcuts | Links from roblox.com. Games are chosen in Roblox |
| Many languages | English only so far |
| Direct3D, exclusive fullscreen, Windows compatibility | Do not exist on Linux |
| Analytics | None |

## What it does not do

Nothing is loaded into Roblox and none of its memory is read or changed. Without MangoHud or a limit, Roblox runs exactly as Sober starts it. With one of them it runs in [gamescope](https://github.com/ValveSoftware/gamescope), pixel for pixel.

On a laptop with two graphics cards the game runs on the fast one and gamescope on the one your screen hangs on. That is on purpose: the other way round can take the whole desktop down.

## Install

Take the file for your system from the [latest release](https://github.com/Araryarch67/Bachira/releases/latest):

| System | Command |
| --- | --- |
| Arch | `sudo pacman -U bachira-*.pkg.tar.zst` |
| Fedora | `sudo dnf install ./bachira-*.rpm` |
| Debian 13, Ubuntu 26.04 | `sudo apt install ./bachira_*.deb` |

MangoHud, low latency and limits need `gamescope`, which not every Debian and Ubuntu has. `mangohud` is optional, for the numbers on the picture.

Or without a package, for your user only. It is built on your computer, for which you need Rust, Qt 6 with its files for building, and flatpak:

```bash
git clone https://github.com/Araryarch67/Bachira && cd Bachira && ./install.sh
```

`./install.sh --remove` takes it away again and leaves Sober and Roblox as they are. Before you remove a package, run `bachira back`, so that Roblox gets its own fonts and pointer back.

## In a terminal

```
bachira play                 opens Roblox
bachira checkup              looks for what is wrong
bachira setup NAME           changes to a setup you kept
bachira studio               opens Roblox Studio
bachira mcp                  for AI programs: the way into the Studio that is open
bachira --help
```

## AI in Roblox Studio

Studio has an MCP server of its own, with which an AI program can read and change the place that is open and run code in it. On Linux it has to run in the same box as Studio, and its folder changes with every update. Bachira takes care of both:

1. Open Studio, and there once: Assistant, Assistant Settings, MCP Servers, **Enable Studio as MCP server**.
2. In Bachira, on the Studio page, turn on the programs you use. It knows Claude Code, Claude Desktop, Codex, Gemini CLI, Antigravity, opencode, Cursor, VS Code, Windsurf, Copilot CLI and Qwen Code, and shows those that are installed. For any other, press **Copy** and put what you get into its MCP settings: the command is `bachira mcp`, over stdio.
3. Under **What AI may do**, choose what is allowed in the game that is open, such as uploading. Roblox keeps this for each game, so the game has to be published first: in Studio, File, Publish to Roblox. The folders to upload from are chosen in Studio: Start Page, Background agents, Permissions.
3. Start that program anew while Studio is open.

Save your work first: with Vinegar from Flathub, Studio has [frozen for some people](https://github.com/vinegarhq/vinegar/issues/1013) when a program connects. Bachira connects with `flatpak enter`, as the makers of Vinegar advise there. Only Vinegar from Flathub is supported.

## Private by default

No login is read, nothing is collected. Names and pictures of the games you played are asked from Roblox without your account. Whether Roblox has trouble comes from its public status page, and can be turned off. The place of a server (ipinfo.io) is only asked when you turn that on.

## Working on it

Written in Rust, with a window in QML. `core` knows no window: one file for each subject, and `ask.rs` is the door to all of them. `window` is the small piece between that and Qt, and the pages are in `qml`. The tests need no internet, no Sober and no screen:

```bash
cargo test
cargo build && tests/window.sh   # opens every page
target/debug/bachira ask state   # what the window gets to see
```

A new number in `Cargo.toml`, with its notes in `CHANGELOG.md`, becomes a release once the Linux workflow has built and tried the packages.

GPL-3.0. Not affiliated with Roblox, VinegarHQ or Corestrap.
