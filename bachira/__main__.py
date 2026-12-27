"""bachira                     opens the window
bachira play [PLACE [SERVER]]  starts Roblox, or a game right away; a link from roblox.com works too
bachira studio                 opens Roblox Studio, and gets it (Vinegar) first when it is missing
bachira report                 writes a file that helps to find out what is wrong
bachira stop                   closes Roblox
bachira preset NAME            light, natural, clear or monster
bachira install                gets Roblox (Sober) from Flathub
bachira back                   gives Roblox its own fonts, pointer and sounds back
bachira settle                 puts fonts, pointer and packs back in place"""
import sys

from . import VERSION
from .core.files import Bad


def main():
    what, *rest = sys.argv[1:] or [""]
    try:
        if what in ("", "activity", "picture", "flags", "look", "settings"):
            from .app import show
            return show(what)
        from .core import activity, graphics, mods, play, prefs, report, setup, sober
        if what == "play":
            place = rest[0] if rest else ""
            play.link(place, *rest[1:2])
            if setup.stage() in ("flatpak", "sober"):
                from .app import show
                return show("")
            if sober.running() and prefs.prefs()["confirm"]:
                from .app import splash
                return splash(place, *rest[1:2])
            play.start(place, *rest[1:2])
        elif what == "splash":
            from .app import splash
            return splash()
        elif what == "watch":
            activity.watch()
        elif what == "studio":
            setup.studio(lambda part, words: None)
        elif what == "report":
            print(report.make())
        elif what == "stop":
            play.stop()
        elif what == "preset" and rest:
            graphics.preset(rest[0])
            print(graphics.PRESETS[rest[0]]["name"])
        elif what == "install":
            setup.install(lambda part, words: print(f"\r{words}  {part:.0%}   ", end="", flush=True))
            print("\nReady. Open Roblox once to finish: bachira play")
        elif what == "settle":
            mods.settle()
        elif what == "back":
            mods.back()
        elif what in ("--version", "-V"):
            print("Bachira", VERSION)
        else:
            print(__doc__)
            return 0 if what in ("help", "--help", "-h") else 2
    except Bad as e:
        print(e, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
