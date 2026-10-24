#!/usr/bin/env python3
"""End-to-end test of the sre program, driven through a pipe.

In a temporary data directory: `sre reset` with the default answers, a
player creates an empire and plays two turns, and a second run finds the
galaxy locked and is told who holds it.

Usage: check_play.py SRE_PROGRAM
"""
import fcntl
import os
import re
import subprocess
import sys
import tempfile

ANSI = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")


def run(program, args, keys, env):
    result = subprocess.run([program] + args, input=keys.encode(), env=env,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=30)
    return result.returncode, ANSI.sub("", result.stdout.decode("utf-8", "replace"))


def expect(condition, message, output):
    if not condition:
        print(output)
        sys.exit("FAILED: " + message)


def main(program):
    with tempfile.TemporaryDirectory() as data:
        env = dict(os.environ, SRE_DATA_DIR=data, LC_ALL="C")

        code, out = run(program, ["reset", "Test Galaxy", "--seed", "42"], "\n" * 9, env)
        expect(code == 0 and "The game was reset." in out, "reset", out)
        expect(os.path.exists(os.path.join(data, "galaxies", "test-galaxy.db")), "galaxy file", out)

        # Create an empire, play two turns (pay all, keep the food, feed
        # the people; buy 5 soldiers in the first), stop, quit.
        keys = ("Testland\n" + "\n" + "4" + "yc\n" + "15\nq" + "y" + "yc\n" + "q" + "n" +
                "q")
        code, out = run(program, ["Test Galaxy"], keys, env)
        expect(code == 0, "play exit code", out)
        expect("You now rule Testland." in out, "empire created", out)
        expect("You receive 33 credits from the Galactic Coordinator!" in out,
               "allowance 10000 / 300 (issue #9)", out)
        expect(out.count("Empire Status") == 2, "two turns", out)
        expect("You have 20 turns of protection left." in out, "protection", out)
        expect("You collect 2760 credits in taxes." in out, "taxes 40 x 23 x 3", out)
        expect("Current quantity available is 70,000." in out, "food market", out)
        expect("List of Players/Scores:" in out, "scores", out)
        expect("Government Spending" in out, "spending screen", out)
        expect("Buy how many soldiers?  [MAX=" in out, "buying soldiers", out)
        expect("[Soldiers=5]" in out, "the soldiers bought", out)

        # The same player again: the empire is kept, three turns are left.
        code, out = run(program, [], "5q", env)
        expect(code == 0 and "Turns Left:  3" in out, "saved turns", out)

        # A turn broken off at the food market (the input ends there)...
        code, out = run(program, [], "4" + "y", env)
        expect(code == 0 and "Welcome to the Solar Food Market" in out, "turn broken off", out)
        # ...resumes at the next session, without producing again.
        code, out = run(program, [], "4" + "c\nq" + "n" + "q", env)
        expect("Continuing previously interrupted turn..." in out, "turn resumed", out)
        expect("megatons of food grown" not in out, "no second production", out)
        expect("Welcome to the Solar Food Market" in out, "resumed at the market", out)
        code, out = run(program, [], "5q", env)
        expect("Turns Left:  2" in out, "the resumed turn counted once", out)

        # Another player holds the galaxy: the next one is told and gives up.
        lock_path = os.path.join(data, "galaxies", "test-galaxy.lock")
        with open(lock_path, "r+") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            lock.seek(0)
            lock.truncate()
            lock.write("somebody 0\n")
            lock.flush()
            code, out = run(program, ["Test Galaxy"], "n", env)
        expect("somebody is playing Test Galaxy" in out, "lock holder shown", out)
        expect(code != 0, "gave up waiting", out)

    # Only root may reset the shared galaxies (/var/games/sre).
    if os.getuid() != 0:
        env = {k: v for k, v in os.environ.items() if k != "SRE_DATA_DIR"}
        code, out = run(program, ["reset"], "", env)
        expect(code != 0 and "Only root can reset a galaxy." in out, "reset refused", out)
    print("play: ok")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    main(sys.argv[1])
