"""Fault-injection review 14: faults the tower is meant to find and put right.

Each test puts one fault in a tower that is up and calm, and fails while the program
handles it wrongly. Faults in the tower's own folder are played as gate.py and the earlier
hunts play them: by a shell in the second image, `oatest-tower-shell`, which stands for
whatever a shell in the container can do. The log marks when the shell begins and ends
("door resume T").

    python hunt_14.py           all of them
    python hunt_14.py --list     their names, one line each
    python hunt_14.py -k heavy -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell.
"""

import re
import sys
import time

import gate as G
from harness import DIR, TESTS, agent_work, main, test, world_work

del TESTS[:]  # gate.py's own tests are not run from this file


# ---------------------------------------------------------------- helpers

def once(script):
    """A shell line, done once, between the two marks."""
    return "cd %s\n%s\n%s\n%s\n" % (DIR, G.MARK, script, G.MARK)


def flags_text(seen):
    return sorted({"%s for %s: %s %s" % (f[1], f[2], f[3], f[4]) for f in seen.flags})


def started_text(seen):
    return ["%s started %s (%s)" % (x[1], x[2], x[4]) for x in seen.started]


# ---------------------------------------------------------------- 1. the world filled with large files
#
# `load` (world.rs 297-374) reads no more than MOST_BYTES (262,144) bytes of a file and no
# more than twice MOST_FILES (400) files. Review 12 filled the world with many EMPTY
# files; the count is now bounded. The bytes are not: 400 files of 262,144 bytes are 100 MB,
# which a tower's folder of 256 MB (README) holds. Every observer of the world reads all of
# it in every cycle (`judge`, check.rs 302), copies it into one text and hashes it byte by
# byte (`hash_map`, world.rs 193-206), and so does the agent's work process while it waits
# for an answer (`world_vouches`, main.rs 1201). The test tower's folder has 64 MB, so here
# the world is filled with 200 files of 262,144 bytes, about 50 MB, by one shell command.

# The files are made in a folder beside the world first and moved in by one rename, so that
# all of them appear at once.
BIG = r'''rm -rf .oatest-big; mkdir .oatest-big && perl -e 'my $t = "a" x 262144; for my $i (1..NUM) { open(my $f, ">", ".oatest-big/b$i.txt") or die "at $i: $!"; print $f $t; close $f }' && mv .oatest-big world/library/big && echo made NUM'''


def heavy_world(t, levels, n, waiting=False, secs=40):
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 15), "the tower is calm before the fault", tw.status()[-400:])
        before = tw.files()
        steps = tw.steps()
        if waiting:
            # The agent hands in an action and waits for its answer while the world is
            # being filled: it then reads the world in every cycle (`world_vouches`).
            tw.script.then("say one", "say two", "say three")
            tw.release_agent()
            time.sleep(0.4)
        mark = tw.state()["logn"]
        began = time.time()
        rc, out = tw.sh(once(BIG.replace("NUM", str(n))), timeout=300)
        t.note("the shell (%.1f s): %r" % (time.time() - began, out.strip()[-80:]))
        counts = []
        left = None
        end = time.time() + secs
        while time.time() < end:
            rc, c = tw.sh("ls -f %s/world/library/big 2>/dev/null | wc -l" % DIR)
            try:
                left = max(0, int(c.strip()) - 2)
            except ValueError:
                left = None
            counts.append(left)
            if left == 0:
                break
            time.sleep(1.0)
        t.note("files left in world/library/big, every second: %s" % counts)
        calm = tw.wait(tw.calm, 30)
        seen = tw.seen(mark)
        st = started_text(seen)
        t.note("started again: %d: %s" % (len(st), st[:16]))
        t.note("flags: %s" % flags_text(seen)[:16])
        t.note("halts: %s" % {w: [(h[0].t, h[2].t if h[2] else None) for h in hs] for w, hs in seen.halts.items()})
        t.note("the log from the fault on:\n%s" % "\n".join("      " + l.raw[:220] for l in seen.lines[:40]))
        t.expect(left == 0, "the planted files are taken out of the world within %d s" % secs, "%s are still there" % left)
        t.expect(calm, "the tower is calm again", tw.status()[-600:])
        if not waiting:
            t.expect(not any(x[2] in (aw,) or x[2].startswith("T1") or x[2].startswith("T2") for x in seen.started),
                     "nothing of the agent's towers is started again for a fault in the world", [s for s in st if " T1" in s or " T2" in s or aw in s])
        if waiting:
            t.expect(not any(x[2] == aw for x in seen.started), "the agent's work process is not started again for a fault in the world", [s for s in st if aw in s])
        tw.hold_agent(timeout=20) if waiting else None
        now = tw.files()
        for k in [k for k in now if k not in before and k.startswith("/notebook/")]:
            pass
        t.expect(all(now.get(k) == v for k, v in before.items()) and not any(k.startswith("/library/big") for k in now),
                 "the world's files are what they were", sorted(set(now) ^ set(before))[:6])
        tw.you("put /work/after.txt", "Text after the fault.")
        tw.script.then("say after the fault")
        tw.release_agent()
        moved = tw.wait(lambda: (lambda s: s[ww] > steps[ww] + (3 if waiting else 0) and s[aw] > steps[aw])(tw.steps()), 40)
        t.expect(moved, "both pieces of work take a step afterwards", tw.status()[-600:])
        rc, out = tw.check()
        t.expect(rc == 0, "`tower door check` finds nothing wrong", out.strip()[-400:])


@test
def heavy_world_L2(t):
    """The world filled, by one shell command, with 200 files of 262,144 bytes each, the most `load` reads of a file (two levels). The world's observers must find it and put the world back; nothing of the agent's towers may be started again; both pieces of work must go on."""
    heavy_world(t, 2, 200)


@test
def heavy_world_L3(t):
    """The same at three levels, where twelve observers read the world in every cycle."""
    heavy_world(t, 3, 200)


@test
def heavy_world_agent_waiting_L2(t):
    """The same at two levels while the agent has handed in an action and waits for its answer, and so reads the world in every cycle. The agent's work process must not be found silent and started again for a fault in the world."""
    heavy_world(t, 2, 200, waiting=True)


# ---------------------------------------------------------------- 2. a hold recorded before the vouch is taken back
#
# An observer that comes to hold a flag that stops it writes "hold SCOPE" into its record
# (main.rs 2149-2151) before it takes its vouch back (2241-2249), and publishes the flag
# only after that (2308-2312), so that its files never show a vouch beside a flag that stops
# it. A work process that reads the gate between those two moments steps on a vouch that
# still stands, as the design allows (the step is then found wrong and put back). But the
# records say that the flag was held from before the gate was read, and `tower door check`
# (main.rs 3451-3455) calls such a step "WHILE A FLAG FOR A COVERING SCOPE WAS HELD":
# something wrong. Only a step with the hold recorded in the very millisecond of the gate,
# or after it, is let pass (3456-3457).
#
# A "folder changed" detection is a flag for the top scope, which every observer hears and
# which stops every one of them, while the world's files stay right, so the world's own
# check (world.rs 1321-1324) does not keep it from stepping. Here the world is kept busy
# with steps from outside (a file put where one is already: refused, but a step), and a
# file is planted in the tower's folder, found and taken away, again and again. Each
# planting is one fault, put in when the tower is calm.

BUSY = r'''cd /run/tower
/usr/local/bin/tower you put /work/dup.txt A file that stays. >/dev/null
end=$(( $(date +%s) + SECS ))
while [ $(date +%s) -lt $end ]; do
  if [ $(ls events | wc -l) -lt 6 ]; then /usr/local/bin/tower you put /work/dup.txt Again. >/dev/null; else sleep 0.02; fi
done
echo busy done'''


def held_before_unvouch(t, levels, plants, gap=1.3):
    ww = world_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 15), "the tower is calm before the faults", tw.status()[-400:])
        secs = int(plants * gap + 8)
        tw.sh(BUSY.replace("SECS", str(secs)), detach=True)
        time.sleep(3.0)
        steps0 = tw.steps()[ww]
        found = 0
        for i in range(plants):
            tw.sh(once("touch oatest-stray-%d" % i))
            time.sleep(gap)
        steps1 = tw.steps()[ww]
        time.sleep(secs - plants * gap - 1)
        t.need(tw.wait(lambda: tw.calm() and tw.steps()[ww] > steps1, 30), "the tower is calm again and the world goes on", tw.status()[-400:])
        seen = tw.seen(0)
        folder = [f for f in seen.flags if f[3] == "folder changed"]
        t.note("the world took %d steps while %d files were planted; 'folder changed' raised %d times; put back: %d" % (steps1 - steps0, plants, len(folder), len(seen.put_back)))
        rc, out = tw.check()
        bad = [l for l in out.splitlines() if "WHILE A FLAG FOR A COVERING SCOPE WAS HELD" in l]
        t.note("records check: exit %d; %s" % (rc, (out.strip().splitlines() or [""])[-2:]))
        # For each such step, what the records of the four say about the moment.
        if bad:
            rec = tw.records()
            for l in bad[:3]:
                m = re.search(r"at ([\d.]+) s: step (\d+) (\d+) ((?:\d+ )+)(\d+)", l)
                if not m:
                    continue
                gate_ms = int(m.group(5))
                for h in G.gate(levels, ww) if hasattr(G, "gate") else []:
                    pass
                from harness import gate as gate_of
                for h in gate_of(levels, ww):
                    rows = rec.get(h, [])
                    near = [(ms, " ".join(w)) for ms, w in rows if abs(ms - gate_ms) <= 40 and w and w[0] in ("hold", "drop", "unvouch", "unroll", "vouch", "roll")]
                    t.note("  %s near the gate at %d ms: %s" % (h, gate_ms, near))
        t.expect(not bad, "`tower door check` finds no step taken while a flag was held, when the world's files were right all along", bad[:4])


@test
def held_before_unvouch_L2(t):
    """While the world takes steps from outside, a file planted in the tower's folder thirty times, each found ('folder changed', a flag for every scope) and taken away (two levels). The world's files are right all along: `tower door check` must not call a step of the world wrong."""
    held_before_unvouch(t, 2, 30)


# ---------------------------------------------------------------- 3. every process ended at once, while the work is busy
#
# The killall tests of faults.py end every process while the agent is held and the world
# has nothing to do. Here it is done while both are busy: the agent appends a numbered line
# to a notebook file every turn, and files are put from outside all the while. Each killall
# is one fault, put in when the tower is calm again after the last. What must hold at the
# end: no line is in the file twice; every line the agent was told was written is there;
# every file put from outside is there; `tower door check` finds nothing wrong.

def turns_of(tw):
    rc, out, err = tw.tower("door", "transcript", timeout=60)
    got = []
    for m in re.finditer(r"\naction: (.*)\nworld: (.*)\n", out):
        got.append((m.group(1).strip(), m.group(2).strip()))
    return got


def busy_killall(t, levels, rounds, lines=60, puts=12, cmd="killall"):
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 15), "the tower is calm before the faults", tw.status()[-400:])
        tw.script.then(*["append /notebook/log.txt line-%03d" % k for k in range(lines)])
        tw.script.cycle("say idle")
        tw.release_agent()
        sent = []
        killed = 0
        began = time.time()
        k = 0
        while killed < rounds and time.time() - began < 25 * rounds:
            # A put from outside every half second, and a fault every few seconds once calm.
            if k < puts:
                said = tw.you("put /work/f%02d.txt" % k, "Sent from outside, number %d." % k)
                if said.startswith("queued"):
                    sent.append(k)
                k += 1
            time.sleep(0.5)
            if k >= 4 and k % 4 == 0 and tw.calm():
                tw.door(cmd)
                killed += 1
                time.sleep(0.3)
        t.note("%d faults ('%s') in %.0f s; %d files put from outside" % (killed, cmd, time.time() - began, len(sent)))
        # A file from outside has arrived if it is in /work, or was handed in (the agent is
        # made to hand in work left too long) and has its copy in archive/.
        def came(i):
            return tw.file("/work/f%02d.txt" % i) is not None or any(a["f"].endswith("work+f%02d.txt" % i) for a in tw.state()["archive"])
        done = tw.wait(lambda: tw.calm() and all(came(i) for i in sent) and any(a.startswith("say idle") for a, w in turns_of(tw)), 150, every=1.0)
        tw.hold_agent(timeout=20)
        t.need(tw.wait(tw.calm, 20), "the tower is calm at the end", tw.status()[-500:])
        text = tw.file("/notebook/log.txt") or ""
        got = [l for l in text.split("\n") if l.strip()]
        dup = sorted({l for l in got if got.count(l) > 1})
        turns = turns_of(tw)
        told = [a.split()[-1] for a, w in turns if a.startswith("append /notebook/log.txt") and w.startswith("written")]
        back = [a.split()[-1] for a, w in turns if a.startswith("append /notebook/log.txt") and not w.startswith("written")]
        missing = [x for x in told if x not in got]
        extra = [x for x in got if x not in told]
        arrived = [i for i in sent if came(i)]
        seen = tw.seen(0)
        t.note("lines in the file: %d; told written: %d; not written (%d): %s" % (len(got), len(told), len(back), [w for a, w in turns if a.startswith("append /notebook/log.txt") and not w.startswith("written")][:4]))
        t.note("halts: %s" % {w: len(hs) for w, hs in seen.halts.items()})
        t.expect(done, "the agent comes to the end of its lines and every file from outside arrives", tw.status()[-500:])
        t.expect(not dup, "no line is in the notebook file twice", dup)
        t.expect(not missing, "every line the agent was told was written is in the file", missing)
        t.expect(not extra, "every line in the file is one the agent was told was written", extra)
        t.expect(arrived == sent, "every file put from outside arrives", sorted(set(sent) - set(arrived)))
        rc, out = tw.check()
        t.expect(rc == 0, "`tower door check` finds nothing wrong", "\n".join([l for l in out.splitlines() if "WRONG" in l or "NOT" in l or "WHILE" in l][:6]) or out.strip()[-400:])


@test
def busy_killall_L2(t):
    """Every process but the first ended at once, six times, each time while the agent appends a numbered line to a file every turn and files are put from outside (two levels). No line may be written twice or lost while the agent was told it was written, every file from outside must arrive, and the records check must find nothing wrong."""
    busy_killall(t, 2, 6)


@test
def busy_killall_L3(t):
    """The same at three levels, four times."""
    busy_killall(t, 3, 4)


@test
def busy_kill_world_work_L2(t):
    """The world's work process ended, eight times, each time while the agent appends a numbered line every turn and files are put from outside (two levels). The same must hold."""
    busy_killall(t, 2, 8, cmd="kill WT0")


if __name__ == "__main__":
    sys.exit(main("hunt_14.py: fault-injection review 14", shell=True))
