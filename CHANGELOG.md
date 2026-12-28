# Changelog

## 0.3.2

- **What AI may do**, on the Studio page: shows whether the game is published, and whether AI programs may upload, publish, sell and more. Each is a switch, and only you can turn it on.
- **Close** ends everything of Studio, and tells when a hanging graphics driver holds on to it. Studio is then not started a second time on top.

## 0.3.1

- AI programs reach Studio again when `bachira mcp` stopped with "Bad server socket".

## 0.3.0

- **Studio** has a page of its own: get it, open and close it, update Vinegar, and choose how it draws, GameMode and Discord.
- Studio is as large as the rest of the desktop on Hyprland, and runs on the fast graphics card on laptops where Vinegar takes the slow one.
- Letters in Studio are drawn as Windows draws them.
- **AI in Studio**: connects Claude Code, Codex, Gemini CLI, Antigravity, opencode, Cursor, VS Code and others with the Studio that is open, each with one switch. `bachira mcp` is the command behind it.

## 0.2.1

Faster and lighter, with nothing taken away:

- The window shows its page in less than half the time, because it no longer starts a dozen small programs first.
- While you play, Bachira needs about a tenth of the memory with full power turned on, and next to no processor time.
- On laptops with two graphics cards, the window of Bachira leaves the one from NVIDIA alone.
- Sharper lines react at once when you change windows.

## 0.2.0

Bachira is now written in Rust. It looks the same, keeps your settings, needs no Python any more, and its window takes about a third less memory.

New, to make Sober better:

- **Checkup** on the new Upkeep page: finds the usual reasons why Roblox is slow or does not start, and mends them with one button.
- **Earlier versions of Sober**, for when the newest one does not work for you.
- **Time played**: the last seven days, and your games.
- **Volume of its own** for Roblox, and on Hyprland quiet while another window is in front.
- **Full power** and a screen that stays on while you play. Both are off at first.
- **Setups**: speed, MangoHud and flags under one name, also as a file for friends.
- **Trouble at Roblox** is shown on the Play page.

Also: turning on Discord or the gamepad now gives Sober every permission it needs for that. Before, Sober could stop with a window about permissions.

The packages are now built for each system, for 64-bit Intel and AMD computers.

## 0.1.1

- The Picture page is gone. Drawing larger than the screen changed the size of menus and the speed of the mouse. Roblox now runs as Sober starts it, at every pixel of your screen.
- **Quality** in one click on the Play page: Roblox decides, Fast or Best. The single choices are on the Flags page.
- **Sharper lines** on Hyprland, off at first: drawn by the desktop while Roblox is fullscreen.
- MangoHud, low latency and limits still use gamescope, now pixel for pixel, with menus of the right size.

## 0.1.0

The first release: a Corestrap alternative for Linux, on top of [Sober](https://sober.vinegarhq.org).

- **Gets Roblox for you**: installs Sober from Flathub.
- **MangoHud**: frame rate, temperatures and load on the picture.
- **Low latency**: a steady pace on fast screens, so no picture waits in line.
- **Sound**: speakers and microphone of its own for Roblox.
- **Activity**: the server you are on, invite links and earlier servers.
- **Looks and mods**: fonts, pointers, emoji, the old avatar editor and packs as .zip.
- **Flags**: an editor for the flags Roblox still allows.
- **Start window** in four styles, and programs that start together with Roblox.
- **Picture**: larger drawing, sharpness and color, in four presets or your own mix. Nothing is loaded into Roblox.

Good to know: installing Sober and Roblox Studio from inside Bachira and the old character sounds are new and little tested. On Debian and Ubuntu, `gamescope` may have to come from another source; without it Bachira runs, but the picture settings, MangoHud and low latency stay off.
