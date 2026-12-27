"""python3 tests/test_all.py: needs no internet, no Sober and no screen. Everything happens in an empty home."""
import json
import os
import re
import sys
import tempfile
import time
import unittest
import zipfile
from pathlib import Path
from unittest import mock

BOX = tempfile.TemporaryDirectory()
HOME = Path(BOX.name)
os.environ.update(HOME=str(HOME), XDG_DATA_HOME=str(HOME / ".local/share"), XDG_CACHE_HOME=str(HOME / ".cache"))
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.dont_write_bytecode = True
from bachira.core import activity, cursor, editor, files, flags, graphics, mods, paths, play, prefs, report, setup, sober, sound  # noqa: E402
from bachira.core.files import Bad  # noqa: E402

FONTS = ["Builder.otf", "RobloxEmoji.ttf", "TwemojiMozilla.ttf", "NotoSansThai.ttf", "Gotham.ttf"]


class Box(unittest.TestCase):
    def setUp(self):
        for p in (paths.SOBER, paths.MINE, paths.CACHE):
            __import__("shutil").rmtree(p, ignore_errors=True)
        files.write(paths.CONFIG, '// keep me\n{"fflags": {"FFlagExample": true}, "enable_hidpi": false, "close_on_leave": false}\n')
        paths.PACKAGES.mkdir(parents=True)
        with zipfile.ZipFile(paths.PACKAGES / "base.apk", "w") as z:
            for f in FONTS:
                z.writestr("assets/content/fonts/" + f, "x")

    def bad(self, f, *a, **k):
        with self.assertRaises(Bad):
            f(*a, **k)


class Settings(Box):
    def test_config(self):
        sober.switch("enable_hidpi", True)
        t = paths.CONFIG.read_text()
        self.assertTrue(t.startswith("// keep me\n"))
        self.assertTrue(sober.config()["enable_hidpi"])
        self.bad(sober.switch, "cookies", True)

    def test_broken_config_stays(self):
        paths.CONFIG.write_text("{ broken")
        self.bad(sober.switch, "enable_hidpi", True)
        self.assertEqual(paths.CONFIG.read_text(), "{ broken")

    def test_flags(self):
        flags.choose(textures=3, edges=2)
        self.assertEqual((flags.current()["textures"], flags.current()["edges"]), (3, 2))
        flags.choose(textures=0)
        self.assertEqual(sober.config()["fflags"], {"FFlagExample": True, "FIntDebugForceMSAASamples": 4})
        self.bad(flags.choose, textures=9)
        self.assertTrue(flags.OURS <= set(flags.ALLOWED))

    def test_editor(self):
        editor.put("FFlagDebugSkyGray", "True")
        editor.put("FIntDebugForceMSAASamples", " 8 ")
        self.bad(editor.put, "FFlagDebugSkyGray", "5")
        self.bad(editor.put, "FIntDebugForceMSAASamples", "many")
        self.bad(editor.put, "FFlagSomethingElse", "true")
        self.assertEqual(editor.load('{"DFIntTextureQualityOverride": 2, "FFlagNope": true}'), {"taken": 1, "ignored": 1})
        self.bad(editor.load, "[1]")
        self.bad(editor.load, "{")
        self.assertEqual(json.loads(editor.text())["DFIntTextureQualityOverride"], 2)

    def test_manage(self):
        flags.choose(edges=3)
        editor.manage(False)
        self.assertEqual(sober.config()["fflags"], {})
        self.assertEqual(flags.current()["edges"], 3)
        self.bad(flags.choose, edges=1)
        editor.drop("FFlagExample")
        editor.manage(True)
        self.assertEqual(sober.config()["fflags"], {"FIntDebugForceMSAASamples": 8})
        self.assertTrue(editor.managed())

    def test_prefs(self):
        prefs.prefer("start", "black")
        prefs.prefer("title", "x" * 999)
        self.assertEqual(len(prefs.prefs()["title"]), 300)
        self.bad(prefs.prefer, "start", "pink")
        self.bad(prefs.prefer, "icon", "/etc/passwd")
        self.bad(prefs.prefer, "nope", 1)


class Sound(Box):
    def test_devices(self):
        rows = json.dumps([{"name": "a", "description": "Headset"}, {"name": "a.monitor"}])
        with mock.patch.object(files, "run", return_value=(0, rows)):
            sound.pick("speaker", "a")
            self.bad(sound.pick, "mic", "a.monitor")
            self.bad(sound.pick, "lamp", "a")
        self.assertEqual(sound.env(), {"PULSE_SINK": "a"})
        with mock.patch.object(files, "run", return_value=(127, "")):
            self.assertEqual(sound.shown()["speaker"]["devices"][-1]["name"], "Not connected right now")
            graphics.change(frame=False)
            self.assertIn("--env=PULSE_SINK=a", play.command())


class Picture(Box):
    def test_presets(self):
        for name in graphics.PRESETS:
            graphics.preset(name)
            self.assertEqual(graphics.which(graphics.look(), flags.current()), name)
        self.bad(graphics.preset, "none")

    def test_frame(self):
        with mock.patch("shutil.which", return_value="/usr/bin/gamescope"):
            graphics.change(scale=1.5, fps=120)
            a = graphics.frame(graphics.look(), (2560, 1600, 240, 1.6))
            self.assertEqual(a[a.index("-w") + 1:][:3], ["3840", "-h", "2400"])
            self.assertIn("Bachira.fx", a)
            self.assertNotIn("@", re.sub(r"//.*", "", (paths.SHADERS / "Bachira.fx").read_text()))
            graphics.change(frame=False)
            self.assertEqual(graphics.frame(graphics.look()), [])
        with mock.patch("shutil.which", return_value=None):
            graphics.change(frame=True)
            self.bad(graphics.frame, graphics.look())

    def test_frame_on_the_card_of_the_screen(self):
        """a frame on the other card froze the whole desktop once"""
        with mock.patch("shutil.which", return_value="/usr/bin/x"), mock.patch.object(graphics, "desktop_card", return_value="8086:7d67"), mock.patch.object(graphics, "nvidia", return_value=True):
            a = play.command()
        self.assertEqual(a[a.index("--prefer-vk-device") + 1], "8086:7d67")
        self.assertFalse([x for x in a[:a.index("--")] if "NV" in x])
        self.assertIn("--env=__NV_PRIME_RENDER_OFFLOAD=1", a[a.index("--"):])

    def test_pace(self):
        self.assertEqual(graphics.speeds(240), [120, 80, 60, 48])
        for look, hz, want in (({}, 240, 240), ({"fps": 60}, 240, 60), ({"quick": True}, 240, 120), ({"quick": True, "fps": 60}, 240, 60), ({"quick": True}, 144, 144)):
            self.assertEqual(graphics.pace(graphics.START | look, hz), want)

    def test_window_from_before_an_update(self):
        with mock.patch.object(play, "BORN", (0, 0)), mock.patch.object(play, "beside") as run:
            self.bad(play.start)
        run.assert_not_called()

    def test_menus_keep_their_size(self):
        with mock.patch("shutil.which", return_value="/usr/bin/x"), mock.patch.object(graphics, "screen", return_value=(2560, 1600, 240, 1.6)):
            graphics.change(scale=1.5)
            a = play.command()
            self.assertIn("--env=SDL_VIDEO_X11_SCALING_FACTOR=2.40", a)
            self.assertEqual(a[a.index("-s") + 1], "2.40")
            graphics.change(frame=False)
            self.assertNotIn("SCALING", " ".join(play.command()))

    def test_hud(self):
        size = (2560, 1600, 240, 1.6)
        with mock.patch("shutil.which", return_value="/usr/bin/x"):
            graphics.change(hud="fps")
            a = graphics.frame(graphics.look(), size)
            self.assertEqual((a[0], a[-2:]), ("env", ["--mangoapp", "--"]))
            self.bad(graphics.change, hud="wrong")
        with mock.patch("shutil.which", return_value=None):
            self.bad(graphics.change, hud="all")

    def test_limits(self):
        self.assertEqual(graphics.change(sharp=900, scale=9)["sharp"], 100)
        self.assertEqual(graphics.look()["scale"], 2.0)
        self.bad(graphics.change, wrong=1)

    def test_example_is_the_same_picture(self):
        """the numbers of the shader in the window are those of the one in the game"""
        data = paths.ROOT / "data"
        def numbers(name, start, end):
            t = (data / name).read_text()
            t = re.sub(r"//.*", "", t[t.index(start):t.index(end)]).replace(", 0.0, 1.0)", ")")      # clamp(x, 0.0, 1.0) is saturate(x)
            return [float(x) for x in re.findall(r"(?<![\w.])\d+\.\d+", t)]
        self.assertEqual(numbers("picture.fx", "float room", "float grain"), numbers("preview.frag", "float room", "fragColor = vec4(clamp"))


class Mods(Box):
    ARROW = mods.POINTERS[0]

    def pack(self, name, **entries):
        f = HOME / (name + ".zip")
        with zipfile.ZipFile(f, "w") as z:
            for k, v in entries.items():
                z.writestr(k, v)
        return f

    def test_font(self):
        src = HOME / "Mine.ttf"
        src.write_text("mine")
        with mock.patch.object(files, "run", return_value=(0, f"{src}\nMine")):
            mods.font("Mine")
            self.bad(mods.font, "Other")
        have = {p.name for p in (paths.OVERLAY / "content/fonts").iterdir()}
        self.assertEqual(have, {"Builder.otf", "Gotham.ttf"})
        mods.font("")
        self.assertEqual(list((paths.OVERLAY / "content/fonts").iterdir()), [])

    def test_what_was_there_comes_back(self):
        f = paths.OVERLAY / self.ARROW
        files.write(f, "theirs")
        mods.pack(self.pack("Arrow", **{"Some folder/" + self.ARROW: "pack", "readme.txt": "no"}))
        self.assertEqual(f.read_text(), "pack")
        self.assertEqual(mods.shown()["packs"][0]["files"], 1)
        mods.pack_on("arrow", False)
        self.assertEqual(f.read_text(), "theirs")

    def test_changed_by_the_person_stays(self):
        mods.pack(self.pack("Two", **{self.ARROW: "pack"}))
        (paths.OVERLAY / self.ARROW).write_text("mine now")
        mods.pack_drop("two")
        self.assertEqual((paths.OVERLAY / self.ARROW).read_text(), "mine now")

    def test_bad_packs(self):
        self.bad(mods.pack, self.pack("Evil", **{"content/../../../out.txt": "x"}))
        self.bad(mods.pack, self.pack("Nothing", **{"a.txt": "x"}))
        (HOME / "no.zip").write_text("no")
        self.bad(mods.pack, HOME / "no.zip")
        self.assertFalse(paths.OVERLAY.exists() and any(paths.OVERLAY.rglob("*.txt")))

    def test_extras(self):
        with mock.patch("urllib.request.urlopen") as u:
            u.return_value.__enter__.return_value.read.return_value = b"something else"
            self.bad(mods.extra, "emoji", "11")
        self.bad(mods.extra, "emoji", "../x")
        for n in mods.EXTRAS["pointer-2006"]:
            files.write(mods.STORE / "extras/pointer-2006" / n, "old")
        mods.extra("pointer", "2006")
        self.assertEqual((paths.OVERLAY / self.ARROW).read_text(), "old")
        self.assertEqual(mods.shown()["extras"], {"pointer": "2006"})
        mods.back()
        self.assertFalse((paths.OVERLAY / self.ARROW).exists())

    def test_png(self):
        b = cursor.png(2, 1, bytes([255, 0, 0, 255, 0, 0, 0, 0]))
        self.assertEqual(b[:8], b"\x89PNG\r\n\x1a\n")


class Activity(Box):
    ID = "0" * 8 + "-1111-2222-3333-" + "4" * 12

    def lines(self, place="123"):
        return [f"info: Roblox: 2026-12-27T07:00:00.000Z,1.0 [FLog::Output] ! Joining game '{self.ID}' place {place} at 10.0.0.1", "[FLog::Network] UDMUX Address = 128.116.1.1, Port = 5 | RCC Server Address = 10.0.0.1, Port = 6"]

    def test_join_and_leave(self):
        r = activity.Reader()
        self.assertEqual([r.line(x) for x in self.lines()], ["join", ""])
        self.assertEqual((r.now["place"], r.now["address"], r.now["type"]), ("123", "128.116.1.1", "public"))
        r.line("[FLog::GameJoinLoadTime] Report game_join_loadtime: referral_page:RequestPrivateGame, universeid:1")
        self.assertEqual(r.now["type"], "private")
        self.assertEqual(r.line("[FLog::Network] Time to disconnect replication data: 0.1"), "left")

    def test_watch(self):
        files.write(paths.LOGS / "a.log", "\n".join([*self.lines(), *self.lines("456"), "leaveUGCGameInternal", ""]))
        (paths.LOGS / "latest.log").symlink_to("a.log")
        runs = iter([True, True])
        prefs.prefer("fresh", False)
        with mock.patch.object(sober, "running", side_effect=lambda: next(runs, False)), mock.patch.object(activity, "_joined"), mock.patch.object(time, "sleep"):
            activity.watch()
        d = activity.book()
        self.assertIsNone(d["now"])
        self.assertEqual([x["place"] for x in d["before"]], ["456", "123"])

    def test_place_is_only_asked_when_wanted(self):
        with mock.patch("bachira.core.web.ask", return_value={"city": "Singapore", "country": "SG"}) as ask:
            self.assertEqual(activity.where("128.116.1.1"), "")
            prefs.prefer("place", True)
            self.assertEqual(activity.where("10.0.0.1"), "")
            ask.assert_not_called()
            self.assertEqual(activity.where("128.116.1.1"), "Singapore, SG")

    def test_helpers(self):
        activity.helper(-1, "Music", "player --quiet")
        activity.helper(0, "Music", "player", False, False)
        self.assertEqual(activity.helpers(), [{"name": "Music", "run": "player", "close": False, "on": False}])
        self.bad(activity.helper, -1, "x", "a 'b")
        activity.helper(0, "", "")
        self.assertEqual(activity.helpers(), [])


class Start(Box):
    ID = Activity.ID

    def test_links(self):
        self.assertEqual(play.link("12", self.ID)[0][-len(self.ID) - 15:], "gameInstanceId=" + self.ID)
        self.assertIn("linkCode=abcdefgh123", play.link("12", "abcdefgh123")[0])
        self.assertEqual(play.link("roblox-player:1+launchmode:play"), ["roblox-player:1+launchmode:play"])
        for wrong in ("--command=sh", "roblox:a b", "http://x", "12;ls", "roblox:x\n--y"):
            self.bad(play.link, wrong)
        self.bad(play.link, "12", "a&b=c&d=e")

    def test_open_already(self):
        with mock.patch.object(sober, "installed", return_value=True), mock.patch.object(sober, "running", return_value=True), mock.patch.object(play, "stop") as stop, mock.patch.object(play, "beside") as beside:
            self.bad(play.start, "12")
            stop.assert_not_called()
            graphics.change(frame=False)
            play.start("12", instead=True)
            stop.assert_called_once()
            self.assertEqual([c.args[0] for c in beside.call_args_list], ["game", "watch", "start"])

    def test_report_keeps_secrets(self):
        files.write(paths.CACHE / "last.log", f"{HOME}/x roblox-player:1+gameinfo:SECRET 128.116.1.1")
        with mock.patch.object(files, "run", return_value=(0, "")):
            f = report.make(HOME)
        with zipfile.ZipFile(f) as z:
            t = "".join(z.read(n).decode() for n in z.namelist())
        for x in ("SECRET", "128.116", str(HOME)):
            self.assertNotIn(x, t)

    def test_anew(self):
        with mock.patch.object(sober, "running", return_value=True):
            self.bad(setup.again)
        with mock.patch.object(sober, "running", return_value=False):
            setup.again()
        self.assertIsNone(paths.roblox())
        self.assertTrue((paths.CACHE / "roblox-before/base.apk").exists())


if __name__ == "__main__":
    unittest.main()
