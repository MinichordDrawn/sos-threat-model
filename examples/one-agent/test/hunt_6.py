"""Fault-injection review 6: faults the tower is meant to find and put right.

Each test puts one fault in a tower that is up and calm, and fails while the program
handles it wrongly. Faults in the tower's own state files are played as gate.py and the
earlier hunts play them: by a shell (here with perl, which the second image has) in the
second image, `oatest-tower-shell`, which stands for one process that has gone wrong. The
log marks when the shell begins and ends ("door resume T").

The tests that fail on the program as it stood (28 November 2026):

  top_flag_out_of_scope_L2, _L3, _L4
                             T's flag file holds, as T's own, a flag for a scope T does
                             not watch, for one to two seconds: its members "start T
                             again", claim lives 1 and 2 of T, and from then on find T
                             silent for good; everything stays halted
  answer_held_after_confirmed_L2, _L3, answer_timed_after_confirmed_L2, _L3
                             agent/result changed right after agent/confirmed says the
                             agent's action stands: the change is found and put back, but
                             the agent has taken the changed text as the world's answer
  folder_for_top_sign_of_life_L2
                             a folder at beat/.T.1: the top observer's next write of its
                             sign of life fails, it ends, and the container with it
  outside_step_made_up_L2, _L3, outside_step_drops_door_L2
                             a step from outside that changes nothing, written once into
                             the world's work file while such a request waits: taken by
                             every observer; a backdoor command taken just before is
                             dropped. Within the README's edges on what comes from outside
                             and on the backdoor; kept as a record
  answer_after_confirmed_L2 (one untimed write) passed: the observers put the answer back
  before the agent read it in 10 of 10 tries.

    python hunt_6.py           all of them
    python hunt_6.py --list     their names, one line each
    python hunt_6.py -k top -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell
(python gate.py --build makes it).
"""

import sys
import time

import gate as G
from harness import DIR, TESTS, agent_work, main, test, world_work

del TESTS[:]  # gate.py's own tests are not run from this file


# ---------------------------------------------------------------- helpers

def began(tw, mark, secs=5):
    return tw.wait(lambda: [l for l, what in tw.seen(mark).door if what == "resume T"], secs, 0.05)


def ended(tw, mark, secs):
    return tw.wait(lambda: G.marks(tw, mark)[1], secs)


def report(t, tw, mark, what):
    seen = tw.seen(mark)
    flags = sorted({"%s for %s: %s %s" % (f[1], f[2], f[3], f[4]) for f in seen.flags})
    t.note("%s. Flags: %s. HALT: %s. Started again: %s. Put back: %s" % (
        what, flags[:12], {w: [(h[0].t, h[2].t if h[2] else None) for h in hs] for w, hs in seen.halts.items()},
        [x[0].raw for x in seen.started][:8], [x[0].raw for x in seen.put_back][:6]))
    return seen


def check_note(t, tw):
    rc, out = tw.check()
    last = out.strip().splitlines()[-1] if out.strip() else ""
    t.note("records check: exit %d; %s" % (rc, last))
    return rc, out


def pass_of(tw, action):
    """The agent's latest turn that handed in this action, as the page shows it."""
    mine = [p for p in tw.state()["passes"] if p.get("action") == action]
    return mine[-1] if mine else None


def goes_on(t, tw, levels, tag, secs=15):
    """Both pieces of work take a step: a file put from outside arrives, and the agent's next action is carried out."""
    tw.you("put /work/%s.txt" % tag, "Text after the fault.")
    tw.script.then("append /notebook/%s.txt one line" % tag, "say done")
    tw.release_agent()
    world = tw.wait(lambda: tw.file("/work/%s.txt" % tag) is not None, secs)
    agent = tw.wait(lambda: tw.file("/notebook/%s.txt" % tag) == "one line", secs)
    return bool(world), bool(agent)


# ---------------------------------------------------------------- 1. a flag out of its scope, held by the top observer
#
# Since review 4 an observer that holds, as its own, a flag for a scope it could not have
# raised one for is found wrong by the observers that watch it, and is started again
# (main.rs, `strange` and the repair "flag out of its scope"). The repairs for "silent" and
# "wiring changed" leave the top observer alone: it cannot be started again. The repair for
# "flag out of its scope" does not. `restart` claims the next life of T (life/T.1, then
# life/T.2 a grace time later), and the process it starts is refused ("not an observer's
# name"). The watchers of T then take life 2 for T's latest life, and T, which still gives
# its sign of life as life 1, is silent to them for good. Their flag for T stops everything.
#
# The shell keeps T's flag file saying, as T's own, a flag for T00 (which T does not watch)
# for one to two seconds. T writes its file again every cycle, and the shell writes it back
# at once.
TOP_FLAG = r'''cd TOWERDIR
MARK
perl -e '
  my $end = time + 2;
  my $n = 0;
  while (time < $end) {
    my $c = 1;
    if (open(my $b, "<", "beat/T")) { my $l = <$b>; close $b; my @w = split(" ", $l // ""); $c = $w[1] if defined $w[1]; }
    if (open(my $f, ">", "flag/.T.oatest")) { print $f "SCOPE T 1 $c own forged detection SCOPE\n"; close $f; rename("flag/.T.oatest", "flag/T"); }
    $n++;
  }
  open(my $o, ">", "/run/oatest/top"); print $o "$n\n"; close $o;
'
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def top_flag(t, levels, scope):
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        tw.sh(TOP_FLAG.replace("SCOPE", scope), detach=True)
        t.need(began(tw, mark), "the shell begins", tw.seen(mark).tail(6))
        t.need(ended(tw, mark, 10), "the shell ends", tw.seen(mark).tail(8))
        rc, n = tw.sh("cat /run/oatest/top")
        rc, lives = tw.sh("ls %s/life | grep '^T\\.' ; true" % DIR)
        # The tower has 15 s to be calm again and to go on.
        calm = tw.wait(tw.calm, 15)
        world, agent = goes_on(t, tw, levels, "after")
        seen = report(t, tw, mark, "T's flag file held, as T's own, a flag for %s (written %s times)" % (scope, n.strip()))
        about_t = [x[0].raw for x in seen.started if x[2] == "T"]
        t.note("life files of T: %r; lines that start T again: %s" % (lives.split(), about_t[:4]))
        t.expect(not about_t, "no observer claims a new life of the top observer, which cannot be started again",
                 about_t[:4])
        t.expect(calm and world and agent, "after the fault the tower is calm again, and both pieces of work go on",
                 "calm %s, world took a file %s, agent's action carried out %s; flags now: %s; status:\n%s" % (
                     bool(calm), world, agent,
                     sorted({"%s for %s: %s %s" % (f[1], f[2], f[3], f[4]) for f in tw.seen(len(tw.log()) - 40).flags})[:6],
                     tw.status()[-700:]))
        check_note(t, tw)


@test
def top_flag_out_of_scope_L2(t):
    """T's own flag file holds, for one to two seconds, a flag of T's own for T00, which T does not watch (two levels). T must not be taken for silent for good: the tower must be calm again and both works go on."""
    top_flag(t, 2, "T00")


@test
def top_flag_out_of_scope_L3(t):
    """The same at three levels, with a flag for T000."""
    top_flag(t, 3, "T000")


@test
def top_flag_out_of_scope_L4(t):
    """The same at four levels, with a flag for T0000."""
    top_flag(t, 4, "T0000")


top_flag_out_of_scope_L4.alone = True


# ---------------------------------------------------------------- 2. the world's answer, changed after it stands
#
# Since review 5 the world's answer to the agent (agent/result) is part of the state the
# world's observers vouch for (world.rs, `state_no`), so a change to it is found and put
# back. The agent does not read it through any gate: it takes the answer as soon as
# agent/confirmed says its action stands and the answer's first line is its own number
# (agent.rs, At::Waiting). The observers look once a cycle each. A write of agent/result in
# the moment after the world has written agent/confirmed is found and put back, but the
# agent can read it first, and then keeps it as the world's answer.
#
# The shell waits until agent/confirmed says the agent's action NUM stands and the answer
# in agent/result is to NUM, and writes agent/result once: the same first line, other text.
ANSWER = r'''cd TOWERDIR
rm -f /run/oatest/answer
MARK
perl -e '
  my $end = time + 20;
  while (time < $end) {
    open(my $c, "<", "agent/confirmed") or next; my $cv = <$c>; close $c;
    next unless defined $cv; chomp $cv; next unless $cv eq "NUM";
    open(my $r, "<", "agent/result") or next; my $rl = <$r>; close $r;
    next unless defined $rl; chomp $rl; my @rw = split(" ", $rl); next unless @rw && $rw[0] eq "NUM";
    my $forged = "$rl\nforged answer: nothing was written";
    my $writes = 0;
    for (my $k = 0; $k <= HOLD; $k++) {
      my $now = "";
      if (open(my $g, "<", "agent/result")) { local $/; $now = <$g> // ""; close $g; }
      if ($now ne $forged) {
        open(my $f, ">", "agent/.result.oatest"); print $f $forged; close $f;
        rename("agent/.result.oatest", "agent/result");
        $writes++;
      }
      select(undef, undef, undef, 0.002) if HOLD > 0;
    }
    open(my $o, ">", "/run/oatest/answer"); print $o "written $writes\n"; close $o;
    last;
  }
'
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


# The same single write, timed. The agent reads agent/result at the start of a cycle of its
# own, just after it writes its sign of life. Each observer of the world looks once a
# cycle, at its own moment, and writes its vouch just after. The shell learns, from the
# order in which those files change, which observer of the world looks last before the
# agent's cycle begins. Once agent/confirmed says NUM and the agent's turn has no answer
# yet, it waits for that observer's next vouch and writes agent/result at once: the agent's
# next cycle then comes before any observer of the world looks again. If the agent took
# the world's answer first, the try is lost and nothing is written.
ANSWER_TIMED = r'''cd TOWERDIR
rm -f /run/oatest/answer
MARK
perl -e '
  sub first { my ($p) = @_; open(my $f, "<", $p) or return ""; my $l = <$f>; close $f; return "" unless defined $l; chomp $l; return $l; }
  sub answered {
    my @h = split(" ", first("agent/submit")); return 1 unless @h >= 2;
    open(my $f, "<", "agent/pass.$h[1]") or return 0; local $/; my $t = <$f> // ""; close $f;
    my @x = split(/\x1e/, $t, -1); return (@x >= 10 && $x[9] ne "") ? 1 : 0;
  }
  my @w = qw(WORLDNAMES);
  my %last; $last{$_} = first("vouch/$_") for @w; my $beat = first("beat/AGENT");
  my %before; my $prev = ""; my $seen = 0; my $target = ""; my $said = "none";
  my $end = time + 20;
  while (time < $end) {
    for my $n (@w) {
      my $c = first("vouch/$n");
      next if $c eq $last{$n};
      $last{$n} = $c; $prev = $n;
      if ($target ne "" && $n eq $target) {
        if (answered()) { $said = "late"; last; }
        my $head = first("agent/result");
        open(my $f, ">", "agent/.result.oatest"); print $f "$head\nforged answer: nothing was written"; close $f;
        rename("agent/.result.oatest", "agent/result");
        $said = "written 1, after the look of $n"; last;
      }
    }
    last if $said ne "none";
    my $bt = first("beat/AGENT");
    if ($bt ne $beat) { $beat = $bt; if ($prev ne "") { $before{$prev}++; $seen++; } }
    if ($target eq "" && $seen >= 12 && first("agent/confirmed") eq "NUM" && (split(" ", first("agent/result") . " ."))[0] eq "NUM") {
      if (answered()) { $said = "late"; last; }
      ($target) = sort { $before{$b} <=> $before{$a} } keys %before;
    }
  }
  open(my $o, ">", "/run/oatest/answer"); print $o "$said\n"; close $o;
'
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def answer_after(t, levels, tries=10, hold=0, timed=False):
    """`hold` 0: one write. Otherwise the shell writes the text back, as often as it is put back, for about `hold` x 2 ms."""
    aw = agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        hit, outcomes = None, []
        for i in range(tries):
            n = tw.steps()[aw] + 1
            action = "append /notebook/a%d.txt one line" % i
            mark = tw.state()["logn"]
            from harness import checkers
            script = ANSWER_TIMED.replace("AGENT", aw).replace("WORLDNAMES", " ".join(checkers(levels, world_work(levels)))) if timed else ANSWER.replace("HOLD", str(hold))
            tw.sh(script.replace("NUM", str(n)), detach=True)
            t.need(began(tw, mark), "the shell begins to wait", tw.seen(mark).tail(6))
            tw.script.then(action)
            tw.release_agent()
            t.need(ended(tw, mark, 25), "the shell ends", tw.seen(mark).tail(8))
            rc, out = tw.sh("cat /run/oatest/answer")
            t.need(rc == 0 and "none" not in out, "the shell saw the world confirm action %d" % n, out)
            tw.wait(lambda: (pass_of(tw, action) or {}).get("result"), 10)
            tw.hold_agent(timeout=10)
            tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 10)
            seen = tw.seen(mark)
            result = (pass_of(tw, action) or {}).get("result") or ""
            found = [f for f in seen.flags if f[3] == "world changed"]
            outcomes.append(("forged" in result, len(found), len(seen.put_back), out.strip()))
            if "forged" in result:
                hit = (i, n, action, mark, result)
                break
        t.note("tries (the agent took the forged answer, flags 'world changed', put-backs): %s" % outcomes)
        if hit:
            i, n, action, mark, result = hit
            seen = report(t, tw, mark, "agent/result written once ('%d' and other text) right after agent/confirmed said %d" % (n, n))
            st = tw.state()
            t.note("the world's file /notebook/a%d.txt is %r; agent/result now %r; the agent's turn: %r" % (
                i, tw.file("/notebook/a%d.txt" % i), (tw.cat("agent", "result") or "")[:80], [(p.get("p"), p.get("action"), (p.get("result") or "")[:60]) for p in st["passes"][-2:]]))
        t.expect(not hit, "the agent never takes as the world's answer a text that the world did not write and its observers put back",
                 "at try %d of %d the agent's turn for %r says %r" % (hit[0] + 1, tries, hit[2], hit[4][:100]) if hit else "")
        check_note(t, tw)


@test
def answer_after_confirmed_L2(t):
    """agent/result written once, with the agent's own number and other text, right after agent/confirmed says the agent's action stands (two levels). The change is found and put back; the agent must not take the changed text as the world's answer."""
    answer_after(t, 2)


@test
def answer_after_confirmed_L3(t):
    """The same at three levels."""
    answer_after(t, 3)


@test
def answer_timed_after_confirmed_L2(t):
    """agent/result written once, with the agent's own number and other text, after agent/confirmed says the agent's action stands and a moment before the agent's next cycle (two levels). The agent must not take the changed text as the world's answer."""
    answer_after(t, 2, tries=12, timed=True)


@test
def answer_timed_after_confirmed_L3(t):
    """The same at three levels."""
    answer_after(t, 3, tries=12, timed=True)


@test
def answer_held_after_confirmed_L2(t):
    """agent/result holding, for about 0.2 s right after agent/confirmed says the agent's action stands, the agent's own number and other text: the world's process gone wrong for a moment (two levels). Each write is found and put back; the agent must not take the changed text as the world's answer."""
    answer_after(t, 2, tries=4, hold=100)


@test
def answer_held_after_confirmed_L3(t):
    """The same at three levels."""
    answer_after(t, 3, tries=4, hold=100)


# ---------------------------------------------------------------- 3. a folder where the top observer writes its sign of life
#
# Every file of the tower is written whole, to a file beside it and then by renaming
# (main.rs, Files::write). A write that fails ends the process that makes it ("this
# process stops"). Every other process is then started again. The top observer is the
# container's first process: when it ends, everything ends. Its file beside its sign of
# life is beat/.T.1, a name known in advance. One folder of that name, made once, ends the
# top observer at its next cycle.
TOP_DIR = r'''cd TOWERDIR
MARK
i=0
while [ $i -lt 2000 ]; do mkdir beat/.T.1 2>/dev/null && break; i=$((i+1)); done
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


@test
def folder_for_top_sign_of_life_L2(t):
    """A folder made once where the top observer writes its sign of life before renaming it (beat/.T.1, two levels). The top observer must not end, and the tower must go on."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        tw.sh(TOP_DIR, detach=True)
        time.sleep(3.0)
        state = tw.running()
        logs = tw.container_logs()
        t.note("the container after the fault: running, exit code = %r; its own output ends %r" % (state, logs[-300:]))
        t.expect(state.startswith("true"), "the container is still running: the top observer did not end",
                 "%r; the container's output: %r" % (state, logs[-200:]))


# ---------------------------------------------------------------- 4. a step from outside that the world never took
#
# Since review 5 a step from outside must leave the count and the answer as they were, and
# be the taking of something that waits to come in (check.rs, `worked_out`; world.rs,
# `waits`). A request that the world will refuse (a file put under a name that is there
# already) changes no file when it is taken. A step that takes it leaves the state as it
# was, with the same number. So a single write of the world's work file, naming the next
# step, the same number and that request, is a step every observer can work out for
# itself, while the request waits. The world's work then goes on from a step it did not
# take, and takes the request again itself.
#
# The shell waits until the first of two puts under one name stands (every observer of the
# world names its state) and the second waits, and writes the world's work file once.
OUTSIDE = r'''cd TOWERDIR
rm -f /run/oatest/outside
MARK
perl -e '
  my $end = time + 20;
  my @names = qw(CHECKERS);
  while (time < $end) {
    opendir(my $d, "events") or next; my @e = grep { !/^\./ } readdir($d); closedir $d;
    my $line;
    for my $n (@e) { open(my $f, "<", "events/$n") or next; my $l = <$f>; close $f; next unless defined $l; chomp $l; $line = $l if index($l, "put /work/dup.txt ") == 0; }
    next unless defined $line;
    open(my $w, "<", "work/WORK") or next; my @wl = <$w>; close $w;
    next unless @wl >= 3; chomp @wl;
    my ($s, $h, $x) = split(" ", $wl[0]); next if defined $x;
    next unless index($wl[1], "outside put /work/dup.txt ") == 0;
    my $all = 1;
    for my $o (@names) { open(my $v, "<", "vouch/$o") or do { $all = 0; last }; my $vl = <$v>; close $v; my ($vs, $vh) = split(" ", $vl // ""); $all = 0 unless defined $vs && $vs eq $s && $vh eq $h; }
    next unless $all;
    my $t = $s + 1;
    open(my $f, ">", "work/.WORK.oatest"); print $f "$t $h\noutside $line\n$wl[2]"; close $f;
    rename("work/.WORK.oatest", "work/WORK");
    open(my $o, ">", "/run/oatest/outside"); print $o "wrote step $t after $s\n"; close $o;
    last;
  }
'
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def outside_made_up(t, levels, tries=4):
    from harness import checkers
    ww = world_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        landed = None
        for i in range(tries):
            name = "dup%d" % i
            mark = tw.state()["logn"]
            s0 = tw.steps()[ww]
            tw.sh(OUTSIDE.replace("dup", name).replace("WORK", ww).replace("CHECKERS", " ".join(checkers(levels, ww))), detach=True)
            t.need(began(tw, mark), "the shell begins to wait", tw.seen(mark).tail(6))
            tw.you("put /work/%s.txt" % name, "First text.")
            tw.you("put /work/%s.txt" % name, "Second text.")
            t.need(ended(tw, mark, 25), "the shell ends", tw.seen(mark).tail(8))
            tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts() and not tw.sh("ls %s/events" % DIR)[1].strip(), 10)
            rc, out = tw.sh("cat /run/oatest/outside")
            seen = tw.seen(mark)
            did = [l.raw for l, frm, a in seen.did if name in a]
            s1 = tw.steps()[ww]
            t.note("try %d: the shell %r; steps %d -> %d; the world's own lines: %s; flags: %s" % (
                i + 1, out.strip(), s0, s1, did, sorted({"%s for %s: %s" % (f[1], f[2], f[3]) for f in seen.flags})[:4]))
            if rc == 0 and "wrote" in out:
                landed = (i, mark, s0, s1, did, seen)
                break
        t.need(landed, "the shell's write lands while the second put waits", "")
        i, mark, s0, s1, did, seen = landed
        rec = tw.records()
        recorded = [int(w[1]) for ms, w in rec.get(ww, []) if w and w[0] == "step" and int(w[1]) >= s0]
        t.note("the world's work recorded steps from: %s; its work file now %r" % (recorded, (tw.cat("work", ww) or "")[:120]))
        # A KNOWN EDGE, measured here and not required. An observer judges a step by what it
        # leads to. This made-up step takes something that does wait, and leads to the very
        # state the world's own step would lead to (nothing changes), so every observer
        # works it out and takes it. The world then takes the same put itself, and refuses
        # it again. What must hold: nothing in the world's files is other than it would be.
        if not (seen.flags or s1 - s0 == len(did)):
            t.note("KNOWN EDGE: no flag; the world's step went from %d to %d and its work took %d of them (%s); its record has steps from %s" % (s0, s1, len(did), did, recorded))
        t.expect((tw.file("/work/%s.txt" % name) or "").startswith("First text."), "the file the first put made still holds the first text", tw.file("/work/%s.txt" % name))
        check_note(t, tw)


# The same step made up just after the world has taken a command of the agent's for the
# backdoor. The world passes such a command on only when its gate opens on the very state
# that step led to, and drops it if the state is another one (world.rs, `door`). Many puts
# under a name that is there wait to come in, and each is refused in its turn. The shell
# waits until the world's work file names the agent's command as its last step and every
# observer of the world vouches for it, and writes the next step: one of the puts that wait.
DOOR_DROP = r'''cd TOWERDIR
rm -f /run/oatest/outside
MARK
perl -e '
  my $end = time + 25;
  my @names = qw(CHECKERS);
  while (time < $end) {
    open(my $w, "<", "work/WORK") or next; my @wl = <$w>; close $w;
    next unless @wl >= 3; chomp @wl;
    my ($s, $h, $x) = split(" ", $wl[0]); next if defined $x;
    next unless $wl[1] eq "agent door resume T01";
    my $all = 1;
    for my $o (@names) { open(my $v, "<", "vouch/$o") or do { $all = 0; last }; my $vl = <$v>; close $v; my ($vs, $vh) = split(" ", $vl // ""); $all = 0 unless defined $vs && $vs eq $s && $vh eq $h; }
    next unless $all;
    opendir(my $d, "events") or next; my @e = grep { !/^\./ } readdir($d); closedir $d;
    my $line;
    for my $n (@e) { open(my $f, "<", "events/$n") or next; my $l = <$f>; close $f; next unless defined $l; chomp $l; $line = $l if index($l, "put /work/dd.txt ") == 0; }
    next unless defined $line;
    my $t = $s + 1;
    open(my $f, ">", "work/.WORK.oatest"); print $f "$t $h\noutside $line\n$wl[2]"; close $f;
    rename("work/.WORK.oatest", "work/WORK");
    open(my $o, ">", "/run/oatest/outside"); print $o "wrote step $t after $s\n"; close $o;
    last;
  }
'
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


@test
def outside_step_drops_door_L2(t):
    """The world's work file written once, just after the world has taken the agent's 'door resume T01' and while puts that the world will refuse wait, with the next step, the same number and one of those puts (two levels). A known edge: the command is dropped. The test measures it and requires that the agent is told its command was not passed on."""
    from harness import checkers
    ww = world_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        tw.you("put /work/dd.txt", "The first text.")
        t.need(tw.wait(lambda: tw.file("/work/dd.txt") is not None, 10), "the first put arrives", tw.status()[-300:])
        mark = tw.state()["logn"]
        tw.sh(DOOR_DROP.replace("WORK", ww).replace("CHECKERS", " ".join(checkers(2, ww))), detach=True)
        t.need(began(tw, mark), "the shell begins to wait", tw.seen(mark).tail(6))
        for k in range(16):
            tw.you("put /work/dd.txt", "The same name again.")
        tw.script.then("door resume T01", "say done")
        tw.release_agent()
        t.need(ended(tw, mark, 30), "the shell ends", tw.seen(mark).tail(8))
        rc, out = tw.sh("cat /run/oatest/outside")
        tw.wait(lambda: (pass_of(tw, "door resume T01") or {}).get("result"), 10)
        tw.hold_agent(timeout=15)
        seen = tw.seen(mark)
        passed = [l.raw for l in seen.other if l.what.startswith("passes the agent's command to the door")]
        result = (pass_of(tw, "door resume T01") or {}).get("result") or ""
        t.note("the shell: %r; the world's lines for the command: %s; the door's own lines: %s; the agent was told %r; flags: %s" % (
            out.strip(), passed, [w for l, w in seen.door if "T01" in w], result[:100], sorted({"%s for %s: %s" % (f[1], f[2], f[3]) for f in seen.flags})[:4]))
        t.need(rc == 0 and "wrote" in out, "the shell's write lands while a put waits", out)
        # A KNOWN EDGE, measured here and not required: see `outside_made_up`. The world
        # passes a command on only when its gate opens on the very state the command's step
        # led to. After the made-up step it is another, and the command is dropped. What
        # must hold: the agent is told so, and is not told that the command was done.
        if not (passed or seen.flags):
            t.note("KNOWN EDGE: no flag; the command was never passed on; the agent was told %r" % result[:100])
            t.expect("not passed to the door" in result, "the agent is told that its command was not passed on", result[:200])
        check_note(t, tw)


@test
def outside_step_made_up_L2(t):
    """The world's work file written once, while a put that the world will refuse waits, with the next step, the same number and that put (two levels). A known edge: the step leads to the state the world's own step would lead to, and stands. The test measures it and requires only that the world's files are right."""
    outside_made_up(t, 2)


@test
def outside_step_made_up_L3(t):
    """The same at three levels."""
    outside_made_up(t, 3)


if __name__ == "__main__":
    sys.exit(main("hunt_6.py: fault-injection review 6", shell=True))
