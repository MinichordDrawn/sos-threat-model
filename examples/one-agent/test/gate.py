"""The gate and a coordinator's word, tried from inside a tower's own folder.

These tests read and write files of a tower's folder directly, which the tower's own
image cannot do: it has no shell. They run the same program and files on a second image,
`oatest-tower-shell`, made from an image with a shell that is already on this machine
(ubuntu:24.04 unless OATEST_SHELL_BASE names another). Nothing is pulled. The image is
made the first time this file is run, and again with `--build`.

  the folder     the files the README lists are there, every wiring file is byte for byte
                 what the wiring says, and a wiring or a folder is put back exactly;
  the gate       a work process reads exactly the four or the eight observers the README
                 names, and takes no step unless every one of them gives a fresh word;
  the edge       what the README lists under "What nobody checks" as "A coordinator's
                 word": one coordinator says that everything beneath it vouches while
                 something beneath it does not. That is one process doing wrong. It is
                 played here by a shell loop that writes the coordinator's word file. The
                 tests record what happens (`-v` shows it) and fail only if a step is
                 taken from a state that is not the work's own.

    python gate.py            all of them
    python gate.py --build    make the second image anew first
    python gate.py --list     their names, one line each

Standard library only. Needs Docker, the image oatest-tower, and an image with a shell.
"""

import re
import sys
import time

from harness import (DIR, SHELL_IMAGE, IMAGE, agent_work, all_names, checkers, coordinator, gate, image_files, main, members, ring_four, ring_of,
                     says_kind, test, watched, work_of, works, world_work)

# The shell that plays a part in a tower. A line "door resume T" in the tower's log marks
# when it begins and ends: `resume` sends the top observer a signal that does nothing.
MARK = "/usr/local/bin/tower door resume T >/dev/null"
NOW = "$(( $(date +%s%N) / 1000000 ))"

# Keeps an observer's word from the work for MS milliseconds: its word file is written
# over, many thousands of times a second, with a word that names no state (WORD is
# "- - 9") or with the word it held when the loop began (WORD is ""): a stale one.
WITHHOLD = r'''cd TOWERDIR
word="WORD"; [ -z "$word" ] && word="$(cat KIND/NAME)"
writer() { end=$(( NOW + MS )); while :; do i=0; while [ $i -lt 100 ]; do echo "$word" > KIND/NAME; i=$((i+1)); done; [ NOW -ge $end ] && break; done; }
MARK
writer & writer & writer & writer
wait
MARK
'''.replace("TOWERDIR", DIR).replace("NOW", NOW).replace("MARK", MARK)

# One coordinator doing wrong: for SECS seconds its word says that everything beneath it
# vouches for whatever state the work's own file names, with the newest wave number.
LIAR = r'''cd TOWERDIR
end=$(( $(date +%s) + SECS ))
while [ $(date +%s) -lt $end ]; do
  i=0; while [ $i -lt 40 ]; do
    read s h rest < work/WORK; read w < wave/ABOVE
    echo "$s $h $w" > roll/.NAME.oatest && mv roll/.NAME.oatest roll/NAME
    i=$((i+1))
  done
done
'''.replace("TOWERDIR", DIR)


def marks(tw, mark):
    """The times of the shell's two marks in the tower's log, in seconds."""
    got = [l.t for l, what in tw.seen(mark).door if what == "resume T"]
    return (got[0], got[1]) if len(got) >= 2 else (None, None)


def steps_of(rec, work):
    """Every step a work process recorded: (time the gate was read, step, state, wave numbers)."""
    return [(int(w[-1]), int(w[1]), int(w[2]), [int(x) for x in w[3:-1]]) for ms, w in rec.get(work, []) if w and w[0] == "step" and len(w) >= 5]


def said(rec, levels, name):
    """Every word an observer recorded: (step, state, wave) -> when."""
    word, out = says_kind(levels, name), {}
    for ms, w in rec.get(name, []):
        if w and w[0] == word and len(w) >= 4:
            out.setdefault((int(w[1]), int(w[2]), int(w[3])), ms)
    return out


def held(rec, name):
    """The times an observer recorded that it held a flag: (scope, from, until)."""
    out, open_ = [], {}
    for ms, w in rec.get(name, []):
        if w[0] == "hold":
            open_[w[1]] = ms
        elif w[0] == "drop" and w[1] in open_:
            out.append((w[1], open_.pop(w[1]), ms))
        elif w[0] == "start":
            out += [(s, a, ms) for s, a in open_.items()]
            open_ = {}
    return out + [(s, a, float("inf")) for s, a in open_.items()]


def quiet(t, tw, mark, what):
    seen = tw.seen(mark)
    t.expect(not seen.flags and not seen.started and not seen.put_back and not seen.wiring_back, "%s: no flag, nothing started again, nothing put back" % what, seen.tail(10))
    return seen


# ---------------------------------------------------------------- the second image, and the folder

@test
def second_image_is_the_same_program(t):
    """The image with a shell holds the same program and the same files as the tower's own image, byte for byte, and a tower runs in it as in the other."""
    a = {f[0]: (f[3], f[5]) for f in image_files(IMAGE, under="usr/") if f[1] == "file"}
    b = {f[0]: (f[3], f[5]) for f in image_files(SHELL_IMAGE, under="usr/share/tower/") if f[1] == "file"}
    b.update({f[0]: (f[3], f[5]) for f in image_files(SHELL_IMAGE, under="usr/local/bin/tower") if f[1] == "file"})
    diff = sorted(k for k in set(a) | set(b) if a.get(k) != b.get(k))
    t.expect(not diff and len(a) > 100, "the program and every file under usr/share/tower are the same in both images (%d files). If not: python gate.py --build" % len(a), diff[:8])
    with t.tower(levels=2, shell=True) as tw, t.tower(levels=2) as plain:
        tw.hold_agent()
        plain.hold_agent()
        t.eq(tw.files(), plain.files(), "the world's files after the agent's first turn, in a tower of each image")
        rc, out = tw.sh("echo hello from a shell")
        t.eq((rc, out.strip()), (0, "hello from a shell"), "what a shell in the second image answers")


@test
def folder_and_wiring_files(t):
    """The tower's folder holds what the README lists, a word file for every coordinator with work beneath it, and every wiring file is byte for byte what the wiring says, at one, two and three levels."""
    for levels in (1, 2, 3):
        with t.tower(levels=levels, shell=True, stand=t.stand if levels >= 2 else None) as tw:
            rc, out = tw.sh("ls %s" % DIR)
            want = sorted(["agent", "archive", "beat", "events", "flag", "life", "log", "once", "outside", "rec", "reserve", "roll", "start", "vouch", "wave", "wiring", "work", "world"])
            t.eq(sorted(out.split()), want, "what the tower's folder holds at %d levels" % levels)
            names = all_names(levels)
            wrong = []
            for n in names:
                if tw.cat("wiring", n) != "".join(x + "\n" for x in watched(levels, n)):
                    wrong.append((n, tw.cat("wiring", n)))
            t.expect(not wrong, "the wiring file of each of the %d observers lists its members, its coordinator and the next member of its ring, one to a line" % len(names), wrong[:3])
            ls = lambda kind: sorted(x for x in tw.sh("ls %s/%s" % (DIR, kind))[1].split())
            # A coordinator with work beneath it says what everything beneath it vouches for.
            rolls = [n for n in names if len(n) <= levels and (levels < 2 or n != "T")]
            t.eq(ls("roll"), sorted(rolls), "the observers that have a word file for what is beneath them at %d levels" % levels)
            vouchers = [n for n in names if len(n) >= levels]
            t.eq(ls("vouch"), sorted(vouchers), "the observers that vouch themselves, those of the rings at the bottom, at %d levels" % levels)
            # Beside the world's work file is the file in which it sets down a step's
            # writes before it begins the step, once it has taken a step.
            t.eq([x for x in ls("work") if not x.endswith(".next")], sorted(works(levels)), "the work files at %d levels" % levels)
            t.eq(ls("beat"), sorted(names + works(levels) + ["page"]), "the processes that give a sign of life at %d levels" % levels)
            # Each word names the state the work's own file names. The agent is held, so the
            # work stands still while the files are read, all in one go.
            if levels >= 2:
                tw.hold_agent()
                for w in works(levels):
                    files = ["work/%s" % w] + ["%s/%s" % (says_kind(levels, o), o) for o in gate(levels, w)]
                    rc, out = tw.sh("cd %s && for f in %s; do head -n 1 $f; echo; done" % (DIR, " ".join(files)))
                    lines = [l.split() for l in out.split("\n") if l.strip()]
                    t.expect(len(lines) == len(files) and all(l[:2] == lines[0][:2] and len(l) == 3 and l[2].isdigit() for l in lines[1:]),
                             "the word of each of the %d observers %s reads names the step and state of its work file, with a wave number" % (len(files) - 1, w), lines)


@test
def wiring_and_folder_put_back_exactly(t):
    """A wiring file changed and a folder made behind the observers' backs: read from inside, the wiring file is afterwards byte for byte what it was, and the folder is gone."""
    with t.tower(levels=3, shell=True) as tw:
        tw.hold_agent()
        for name in ("T101", "T02", "T2", "T"):
            was = tw.cat("wiring", name)
            t.eq(was, "".join(x + "\n" for x in watched(3, name)), "the wiring file of %s before" % name)
            mark = tw.state()["logn"]
            tw.door("wiring %s" % name)
            ok = tw.wait(lambda: tw.cat("wiring", name) == was and any(x[2] == name for x in tw.seen(mark).wiring_back) and tw.calm(), 10)
            t.expect(ok, "the wiring file of %s is byte for byte what it was, the log says it was put back, and the tower is calm" % name, (tw.cat("wiring", name), tw.seen(mark).tail(6)))
        before = tw.sh("cd %s/world && find . | sort" % DIR)[1]
        mark = tw.state()["logn"]
        t.has(tw.door("touch /forged/deep/empty.txt"), "behind the observers' backs", "the backdoor's answer")
        ok = tw.wait(lambda: tw.seen(mark).put_back and tw.calm(), 10)
        after = tw.sh("cd %s/world && find . | sort" % DIR)[1]
        t.expect(ok and after == before and "forged" not in after, "every file and folder of the world is what it was: the new folders are gone with the file", [x for x in after.split() if x not in before.split()])


# ---------------------------------------------------------------- the gate

def gate_words(t, levels, word, names=None, kinds=None, ms=900):
    """Each observer a work process reads, one after another: its word is kept from the
    work for a while. `word` "- - 9" names no state. `word` "" is the word it gave last,
    again and again: a stale one."""
    how = "names no state" if word else "is the one it gave last, stale"
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        ww, aw = world_work(levels), agent_work(levels)
        todo = names or (gate(levels, ww) + gate(levels, aw))
        for k, name in enumerate(todo):
            work = work_of(levels, name) or ww
            kind = (kinds or {}).get(name) or says_kind(levels, name)
            t.need(tw.wait(tw.calm, 10), "the tower is calm before the word of %s is kept back" % name, tw.status())
            st = tw.state()
            mark, at = st["logn"], tw.steps(st)
            if work == aw:
                tw.hold_agent()
            tw.sh(WITHHOLD.replace("WORD", word).replace("KIND", kind).replace("NAME", name).replace("MS", str(ms)), detach=True)
            # Something for the work to do meanwhile: three files for the world to take, or
            # the agent's next action to hand in.
            time.sleep(0.15)
            if work == ww:
                for i in range(3):
                    tw.you("put /work/g%d-%d.txt" % (k, i), "Text.")
            else:
                tw.release_agent()
            got = tw.wait(lambda: marks(tw, mark)[1] and not tw.seen(mark).open_halts() and tw.calm() and marks(tw, mark), 12)
            t.need(got, "the shell loop for %s runs and ends, and the tower is calm again" % name, tw.seen(mark).tail(8))
            t0, t1 = got
            seen = tw.seen(mark)
            rec = tw.records()
            # The work halts, and says which word it lacks.
            hs = seen.halts.get(work, [])
            if t.expect(len(hs) >= 1 and set(seen.halts) == {work}, "with the word of %s kept back (it %s), %s logs HALT and the other work does not" % (name, how, work), "HALT logged by %s" % {w: len(h) for w, h in seen.halts.items()}):
                why = hs[0][1]
                lacking = re.findall(r"(?:^|; )(T[0-2]*) has not vouched", why)
                named = re.findall(r"(?:^|; )(T[0-2]*) (?:is silent|holds a flag for|vouches|has not vouched)", why)
                t.eq(named, gate(levels, work), "the observers the HALT gives a reason for")
                # A member's missing word shows in its coordinator too, which can no longer speak for it.
                above = [o for o in (coordinator(name),) if o in gate(levels, work)]
                t.expect(name in lacking and set(lacking) <= {name, *above}, "the HALT says %s has not vouched%s, and that the others vouch" % (name, " (and %s above it, which cannot speak for it)" % above[0] if above else ""), why)
                t.expect(hs[-1][2] is not None, "%s says 'working again' when the word is given again" % work, seen.tail(6))
            # No step while the word is kept back, but one on words that all the observers did give.
            mine = [s for s in steps_of(rec, work) if t0 * 1000 + 70 < s[0] < t1 * 1000 - 15]
            unexplained = []
            for at_gate, step, state, waves in mine:
                for o, w in zip(gate(levels, work), waves):
                    when = said(rec, levels, o).get((step, state, w))
                    if when is None or when > at_gate:
                        unexplained.append((at_gate, o, w))
            if mine and not unexplained:
                t.note("%d step(s) of %s while the loop for %s ran: each on a word that %s itself gave in that moment, between two writes of the loop" % (len(mine), work, name, name))
            t.expect(not unexplained and len(mine) <= 1, "%s takes no step while the word of %s is kept back (%.2f to %.2f s)" % (work, name, t0, t1),
                     "%d steps; without a recorded word: %s" % (len(mine), unexplained[:4]))
            quiet(t, tw, mark, "while the word of %s is kept back" % name)
            # And it goes on afterwards: what waited is taken.
            if work == ww:
                ok = tw.wait(lambda: all(tw.file("/work/g%d-%d.txt" % (k, i)) is not None for i in range(3)), 10)
                took = [l.t for l, frm, a in tw.seen(mark).did if frm == "outside"]
                t.expect(ok and len(took) == 3 and sum(1 for x in took if x < t1 - 0.02) <= 1, "the three files that waited are taken once the word is given again", "taken at %s s" % took)
            else:
                ok = tw.wait(lambda: tw.steps()[aw] > at[aw], 15)
                t.expect(ok, "the agent hands its action in once the word is given again", tw.steps())
        rc, out = tw.check()
        t.expect(rc == 0 and "nothing wrong found in the records" in out, "the records check finds nothing wrong", out[-600:])


for lv in (2, 3):
    def run(t, lv=lv):
        gate_words(t, lv, "- - 9")
    run.__name__ = "gate_word_kept_back_L%d" % lv
    run.__doc__ = "At %s, the word of each of the four observers the world's work reads and of the eight the agent's reads is kept back in turn: each time that work halts, names the word it lacks, takes no step, and the other work does not halt." % {2: "two levels", 3: "three levels"}[lv]
    test(run)


@test
def gate_word_stale_L3(t):
    """The word of an observer is left standing as it last gave it, with its old wave number: the work does not step on a word that is not fresh. Tried on a head and a member of each of the three towers, three levels."""
    gate_words(t, 3, "", names=["T0", "T02", "T1", "T11", "T2", "T20"])


@test
def gate_reads_no_one_else_L3(t):
    """At three levels the work does not read the observers of the rings at the bottom itself: with the vouch of one of them kept back, its coordinator takes its own word back within a cycle or two, and that is what halts the work."""
    with t.tower(levels=3, shell=True) as tw:
        tw.hold_agent()
        for name in ("T000", "T121"):
            work, coord = work_of(3, name), coordinator(name)
            st = tw.state()
            mark = st["logn"]
            tw.sh(WITHHOLD.replace("WORD", "- - 9").replace("KIND", "vouch").replace("NAME", name).replace("MS", "900"), detach=True)
            got = tw.wait(lambda: marks(tw, mark)[1] and not tw.seen(mark).open_halts() and tw.calm() and marks(tw, mark), 12)
            t.need(got, "the shell loop for %s runs and ends" % name, tw.seen(mark).tail(8))
            seen = tw.seen(mark)
            hs = seen.halts.get(work, [])
            if t.expect(hs and set(seen.halts) == {work}, "with the vouch of %s kept back, %s halts" % (name, work), {w: len(h) for w, h in seen.halts.items()}):
                lacking = re.findall(r"(?:^|; )(T[0-2]*) has not vouched", hs[0][1])
                t.expect(name not in hs[0][1].split() and coord in lacking and set(lacking) <= {coord, coordinator(coord)},
                         "the HALT does not name %s: it says that %s has not vouched (and %s above it)" % (name, coord, coordinator(coord)), hs[0][1])
            # The coordinator took its word back: its record has no word in that time.
            rec = tw.records()
            t0, t1 = got
            n = sum(1 for (s, h, w), ms in said(rec, 3, coord).items() if t0 * 1000 + 100 < ms < t1 * 1000 - 30)
            t.expect(n <= 1, "%s records no word for what is beneath it while the vouch of %s is kept back" % (coord, name), "%d words recorded" % n)
            quiet(t, tw, mark, "while the vouch of %s is kept back" % name)


# ---------------------------------------------------------------- a coordinator's word

def liar(tw, name, secs):
    """Starts the shell loop that makes one coordinator say that everything beneath it vouches."""
    work = work_of(tw.levels, name)
    tw.sh(LIAR.replace("SECS", str(secs)).replace("WORK", work).replace("ABOVE", coordinator(name)).replace("NAME", name), detach=True)
    time.sleep(0.6)


def honest(levels, work, lying):
    """The observers that check a piece of work themselves and are not beneath the coordinator that lies."""
    return [o for o in checkers(levels, work) if not o.startswith(lying)]


def own_state(t, tw, rec, work, lying, since, until):
    """Was every step in this time taken from a state that is the work's own? The measure:
    each observer that checks the work itself and is not beneath the lying coordinator
    vouched for exactly that step and state before the gate was read. Returns the steps."""
    lv = tw.levels
    mine = [s for s in steps_of(rec, work) if since * 1000 < s[0] < until * 1000]
    judges = honest(lv, work, lying)
    vouched = {o: {} for o in judges}
    for o in judges:
        for ms, w in rec.get(o, []):
            if w and w[0] == "vouch" and len(w) >= 4:
                vouched[o].setdefault((int(w[1]), int(w[2])), ms)
    foreign = []
    for at_gate, step, state, waves in mine:
        missing = [o for o in judges if vouched[o].get((step, state), float("inf")) > at_gate]
        if missing:
            foreign.append("step %d, state %d, gate read at %d ms: not vouched for by %s" % (step, state, at_gate, missing[:4]))
    t.expect(not foreign, "every step %s took in that time was from a state that each of the %d observers outside %s's part of the tower had vouched for: the work's own" % (work, len(judges), lying),
             foreign[:4])
    return mine


def under_flag(rec, lv, work, lying, steps):
    """Of these steps, those taken while an observer beneath the lying coordinator held a flag that stops it."""
    beneath = [o for o in checkers(lv, work) if o.startswith(lying)]
    holds = [(o, s, a, b) for o in beneath for s, a, b in held(rec, o) if ring_of(lv, o).startswith(s) or s.startswith(lying)]
    return [st for st in steps if any(a < st[0] < b for o, s, a, b in holds)]


def coordinators_word(t, levels, lying, fault, world_side=True):
    """One coordinator says that everything beneath it vouches. Then a fault beneath it."""
    work = work_of(levels, lying)
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        st = tw.state()
        files = tw.files(st)
        mark = st["logn"]
        liar(tw, lying, 7)
        t.expect(tw.calm(), "with %s only saying what is so, the tower is calm" % lying, tw.status())
        if work == ww:
            for i in range(4):
                tw.you("put /work/c%d.txt" % i, "Text %d." % i)
        else:
            tw.script.then("say one", "say two", "say three", "say four")
            tw.release_agent()
        said_ = tw.door(fault)
        if work == ww:
            for i in range(4, 12):
                tw.you("put /work/c%d.txt" % i, "Text %d." % i)
        time.sleep(7.5)   # the liar's loop ends
        ok = tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15)
        seen = tw.seen(mark)
        rec = tw.records()
        t0 = next((l.t for l, w in seen.door if not w.startswith("resume")), None)
        t.need(t0 is not None, "the log has the backdoor's line for '%s'" % fault, [w for l, w in seen.door])
        # What happened, for the record.
        flags = sorted({"%s for %s: %s %s" % (f[1], f[2], f[3], f[4]) for f in seen.flags})
        steps = own_state(t, tw, rec, work, lying, t0, t0 + 7.5)
        flagged = under_flag(rec, levels, work, lying, steps)
        t.note("'%s' with %s saying that everything beneath it vouches. Flags: %s" % (fault, lying, flags))
        t.note("%s took %d steps in the seconds after it, %d of them while an observer beneath %s held a flag that stops it. HALT lines: %s. Put back: %s. Started again: %s" % (
            work, len(steps), len(flagged), lying, {w: [(h[0].t, h[2].t if h[2] else None) for h in hs] for w, hs in seen.halts.items()},
            [x[0].raw for x in seen.put_back], [x[0].raw for x in seen.started]))
        rc, out = tw.check()
        t.note("`tower door check` afterwards: exit code %d; %s" % (rc, "; ".join(l.strip() for l in out.splitlines() if l.startswith("  ") or "WRONG" in l or "nothing wrong" in l)[:600]))
        # What must hold whatever the coordinator says.
        t.expect(ok, "when the coordinator says only what is so again, the tower is calm: no flag, all work working and right", tw.status())
        other = aw if work == ww else ww
        t.expect(other not in seen.halts, "the other work, %s, does not halt" % other, {w: len(h) for w, h in seen.halts.items()})
        now = tw.files()
        if work == ww:
            want = dict(files)
            for i in range(12):
                want["/work/c%d.txt" % i] = "Text %d.\n\n(Your answer file /answers/c%d.txt holds 1200 characters.)" % (i, i)
                want["/answers/c%d.txt" % i] = ""
            # What waited has been taken when the files stand still.
            last = None
            for _ in range(12):
                now = tw.files()
                if now == want or now == last:
                    break
                last = now
                time.sleep(1.0)
            foreign = sorted(k for k in now if k not in want or now[k] != want[k])
            t.expect(not foreign, "nothing is in the world that a step did not put there: every file is what it was, or one of the twelve that were put, whole", foreign[:8])
            lost = sorted(k for k in want if k not in now)
            if lost:
                t.note("LOST: %d of the 12 files put from outside are not in the world at the end, though each was queued: %s. A step that took one was put back after its request had been cleared away." % (len([k for k in lost if k.startswith("/work/")]), lost))
            else:
                t.note("all twelve files put from outside are in the world at the end, each once")
        else:
            # The agent only said things, and wrote up the halts it was told of.
            now.pop("/notebook/incidents.txt", None)
            t.eq(now, files, "the world's files, but for the agent's own write-up of a halt")
            did = [a for l, a in seen.agent_did()]
            given = tw.script.actions_given()
            mine = [a for a in did if a != "log" and not a.startswith("append /notebook/incidents.txt ")]
            t.expect(all(a in given for a in mine) and len(mine) == len(set(mine)), "every action the world took from the agent is one the agent's model gave, or one the tower began for it after a halt, and none was taken twice", (did, given))
            t.note("the agent's model gave %s; the world took %s" % (given, did))
        return seen


# Beyond the edge, for controls.py only: all eight observers the agent's work reads say
# that everything beneath them vouches for an action that was forged at the backdoor.
LIARS = r'''cd TOWERDIR
end=$(( $(date +%s) + SECS ))
while [ $(date +%s) -lt $end ]; do
  i=0; while [ $i -lt 20 ]; do
    read w < wave/T
    for n in NAMES; do echo "1 STATE $w" > roll/.$n.oatest && mv roll/.$n.oatest roll/$n; done
    i=$((i+1))
  done
done
'''.replace("TOWERDIR", DIR)


def number_of(text):
    """The number the tower gives a text (world.rs, hash_text)."""
    h = 0xcbf29ce484222325
    for b in text.encode("utf-8"):
        h = ((h ^ b) * 0x100000001b3) % (1 << 64)
    return h


def eight_false_words(t):
    """Not a test of the tower: the measure the tests of the coordinator's word use, shown
    to fail where it must. With all eight words false at once, an action forged at the
    backdoor before the agent has handed anything in is taken by the world."""
    action = "rm /README"
    tw = t.tower(levels=3, shell=True, first_turn=False)
    tw.script.hold()
    with tw:
        tw.hold_agent()
        names = gate(3, agent_work(3))
        mark = tw.state()["logn"]
        tw.sh(LIARS.replace("SECS", "40").replace("STATE", str(number_of(action))).replace("NAMES", " ".join(names)), detach=True)
        time.sleep(0.6)
        # The agent's own observers take a forged action away within a cycle, and the first
        # of twenty-four to look is quick. The world looks once a cycle. So the forging is
        # done many times over, until the world is the first to look.
        k = 0
        for round_ in range(15):
            for _ in range(30):
                tw.door("forge %s" % action)
                k += 1
            if any(a == action for l, a in tw.seen(mark).agent_did()):
                break
        seen = tw.seen(mark)
        t.note("with eight false words and the action forged %d times: %s" % (k, [l.raw for l, a in seen.agent_did()]))
        did = [a for l, a in seen.agent_did()]
        t.expect(not any(a == action for a in did), "the world takes no action that the agent's model did not give", did)
        t.expect(tw.file("/README") is not None, "/README is still in the world", "it is gone")


@test
def coordinators_word_world_L3(t):
    """The edge, in the world's tower at three levels: T00 says that everything beneath it vouches, and its member T000 is ended. Recorded: whether the world's work halts, what steps it takes meanwhile, what is put back. It fails only if a step is taken from a state that is not the work's own."""
    coordinators_word(t, 3, "T00", "kill T000")


@test
def coordinators_word_agent_L3(t):
    """The edge, in the agent's first tower at three levels: T12 says that everything beneath it vouches, and its member T121 is ended, while the agent has actions to hand in."""
    coordinators_word(t, 3, "T12", "kill T121")


@test
def coordinators_word_changed_file_L3(t):
    """The edge with a state that is not the work's own: T00 says that everything beneath it vouches for whatever the work file names, and a file is changed behind the observers' backs. The other two rings of the world's tower do not vouch for the changed files, so no step may be taken from them."""
    seen = coordinators_word(t, 3, "T00", "edit /README forged text")
    t.expect(any(f[3] == "world changed" for f in seen.flags) and seen.put_back, "the changed file is found and put back by observers of the world's tower", seen.tail(10))


@test
def coordinators_word_deep_L4(t):
    """The edge one level further down, at four levels: T010, a coordinator the work does not read, says that everything beneath it vouches, and its member T0102 is ended. The coordinators above it pass its word on."""
    coordinators_word(t, 4, "T010", "kill T0102")


# A tower of four levels beside another tower on a busy machine has had observers found
# silent that were only slow, which halts work the fault did not touch. It runs alone.
coordinators_word_deep_L4.alone = True


@test
def coordinators_word_head_L2(t):
    """At two levels the head of a tower has only observers of a ring at the bottom beneath it, and the work reads those itself: with T0 saying that everything beneath it vouches and T01 ended, the world's work halts as in an honest tower."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        st = tw.state()
        mark = st["logn"]
        liar(tw, "T0", 4)
        for i in range(3):
            tw.you("put /work/h%d.txt" % i, "Text.")
        time.sleep(0.4)
        mark = tw.state()["logn"]
        tw.door("kill T01")
        for i in range(3, 6):
            tw.you("put /work/h%d.txt" % i, "Text.")
        time.sleep(4.5)
        t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 10), "the tower is calm afterwards", tw.status())
        seen = tw.seen(mark)
        rec = tw.records()
        hs = seen.halts.get("WT0", [])
        # While T0 goes on saying what is not so it is started again every third of a
        # second, and between two of those the work can come to work for a moment and
        # halt again. So it is one halt or a few, and every one of them ends.
        if t.expect(len(hs) >= 1 and all(h[2] is not None for h in hs), "the world's work logs HALT and 'working again', though T0 says that everything beneath it vouches", seen.tail(10)):
            t.note("HALT lines of the world's work: %d" % len(hs))
            t.has(hs[0][1], "T01 is silent", "the HALT's reasons") if "T01 is silent" in hs[0][1] else t.expect("holds a flag for T0" in hs[0][1], "the HALT names the flag for T0 or the silence of T01", hs[0][1])
            flag_at = min(f[0].t for f in seen.flags)
            bad = [s for s in steps_of(rec, "WT0") if flag_at * 1000 + 70 < s[0] < hs[0][2].t * 1000 - 15]
            t.expect(not bad, "the world's work takes no step from two cycles after the flag until it works again (%.2f to %.2f s)" % (flag_at, hs[0][2].t), bad[:4])
        t.expect(tw.wait(lambda: all(tw.file("/work/h%d.txt" % i) is not None for i in range(6)), 10), "all six files arrive afterwards", sorted(f["p"] for f in tw.state()["world"]))


if __name__ == "__main__":
    sys.exit(main("gate.py: the gate and a coordinator's word", shell=True))
