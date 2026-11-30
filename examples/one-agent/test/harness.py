"""What the test files share: test towers in Docker, reading what a tower reports,
the wiring as the README states it, and a small runner.

Everything made here has a name that begins `oatest-`: the containers, and one network
for each run. Pages are published on 127.0.0.1 only, on ports 18200 to 18279. Nothing
else on the machine is started, stopped, removed, inspected or sent anything.

Standard library only.
"""

import atexit
import json
import os
import re
import socket
import subprocess
import sys
import threading
import time
import traceback

IMAGE = os.environ.get("OATEST_IMAGE", "oatest-tower")
# The same program and files on an image that has a shell, for the tests that read or write
# a file of the tower's folder directly. `build_shell_image` makes it.
# Both names can be set, so that a second pair of images can be built and used while
# someone else is using the first.
SHELL_IMAGE = os.environ.get("OATEST_SHELL_IMAGE", "oatest-tower-shell")
SHELL_BASE = os.environ.get("OATEST_SHELL_BASE", "ubuntu:24.04")
TOWER = "/usr/local/bin/tower"
DIR = "/run/tower"
PAGE_PORTS = range(18200, 18280)
NEVER = (8138, 8140, 8141, 11434)
PREFIX = "oatest-"
RUN = str(os.getpid())
CYCLE = 0.033

_lock = threading.Lock()
_ports = set()
_made = set()      # containers this run made and has not removed
_net = [None]      # the network of this run, once made
_count = [0]


# ---------------------------------------------------------------- docker, by exact name only

def own(name):
    """Refuses any name that is not one of this suite's."""
    if not isinstance(name, str) or not name.startswith(PREFIX) or not re.fullmatch(r"[A-Za-z0-9_.-]+", name):
        raise RuntimeError("refused: %r is not a name that begins %s" % (name, PREFIX))
    return name


def docker(*args, timeout=120):
    """Runs the docker command line. Callers pass only names checked by `own`."""
    try:
        return subprocess.run(["docker", *args], capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=timeout)
    except subprocess.TimeoutExpired as e:
        return subprocess.CompletedProcess(e.cmd, 124, e.stdout or "", "timed out after %s s" % timeout)


def image_there(image=None):
    image = own(image or IMAGE)
    r = docker("image", "inspect", "--format", "{{.Id}}", image)
    return r.returncode == 0


def build_shell_image(base=None):
    """Makes the image oatest-tower-shell: what tower/Dockerfile puts in an image, on a
    base image with a shell that is already on this machine. Nothing is pulled and nothing
    is built from a Dockerfile, which could ask a registry about the base: a container is
    made from the base, the files are copied in, and the container is kept as an image.
    The base image itself is only read. Returns what was done, in words."""
    base = base or SHELL_BASE
    here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    r = docker("image", "ls", "--format", "{{.Repository}}:{{.Tag}}")
    if base not in r.stdout.split():
        raise RuntimeError("the image %s is not on this machine, and nothing is pulled. Name one that is, with a shell, in OATEST_SHELL_BASE" % base)
    name = new_name("shellbuild")
    with _lock:
        _made.add(name)
    def must(r, what):
        if r.returncode != 0:
            raise RuntimeError("%s failed: %s" % (what, (r.stderr or r.stdout).strip()[:300]))
    try:
        must(docker("create", "--name", name, "--entrypoint", "/bin/sleep", base, "infinity"), "docker create")
        must(docker("start", own(name)), "docker start")
        must(docker("exec", name, "mkdir", "-p", "/usr/local/bin", "/usr/share/tower/seed", "/usr/share/tower/shelf", DIR), "mkdir")
        for src, to in (("tower/target/x86_64-unknown-linux-musl/release/tower", "/usr/local/bin/tower"), ("seed/.", "/usr/share/tower/seed/"),
                        ("library", "/usr/share/tower/seed/library"), ("wikipedia", "/usr/share/tower/shelf/wikipedia"), ("docs", "/usr/share/tower/shelf/docs")):
            must(docker("cp", os.path.join(here, *src.split("/")), "%s:%s" % (name, to), timeout=300), "docker cp %s" % src)
        # As the program's .dockerignore has it: the world begins without library/about.
        must(docker("exec", name, "sh", "-c", "rm -rf /usr/share/tower/seed/library/about && chmod 755 /usr/local/bin/tower && chmod -R a+rX /usr/share/tower"), "the last touches")
        env = "ENV TOWER_DIR=/run/tower TOWER_LEVELS=2 TOWER_MS=33 TOWER_SEED=/usr/share/tower/seed TOWER_SHELF=/usr/share/tower/shelf TOWER_MODEL_AT=sos-model:11434 TOWER_MODEL=qwen3:30b"
        must(docker("commit", "--change", 'ENTRYPOINT ["/usr/local/bin/tower","run"]', "--change", "CMD []", "--change", "WORKDIR /", "--change", env, own(name), own(SHELL_IMAGE), timeout=300), "docker commit")
    finally:
        remove_container(name)
    return "made %s from %s and the program's files" % (SHELL_IMAGE, base)


def network():
    with _lock:
        if _net[0] is None:
            name = own("%snet-%s" % (PREFIX, RUN))
            r = docker("network", "create", name)
            if r.returncode != 0:
                raise RuntimeError("the network %s could not be made: %s" % (name, r.stderr.strip()))
            _net[0] = name
        return _net[0]


def remove_container(name):
    own(name)
    r = docker("rm", "-f", name)
    with _lock:
        _made.discard(name)
    return r


def cleanup():
    """Removes what this run made, each by its exact name."""
    for name in sorted(_made):
        remove_container(name)
    with _lock:
        name, _net[0] = _net[0], None
    if name:
        docker("network", "rm", own(name))


atexit.register(cleanup)


def run_once(tag, env=None, init=False, timeout=25):
    """Runs the image once, as the tower is run, and waits for it to end. Returns the
    exit code, what it printed, and whether it had to be removed because it went on
    running. With `init`, Docker's own init process is the container's first process."""
    name = new_name(tag)
    args = ["run", "--name", name, "--read-only", "--tmpfs", "/run/tower:size=64m", "--tmpfs", "/run/oatest:size=32m", "--network", network()]
    if init:
        args.append("--init")
    for k, v in (env or {}).items():
        args += ["-e", "%s=%s" % (k, v)]
    with _lock:
        _made.add(name)
    r = docker(*args, own(IMAGE), timeout=timeout)
    went_on = r.returncode == 124
    remove_container(name)
    return r.returncode, (r.stdout or "") + (r.stderr or ""), went_on


def image_files(image=None, under=None):
    """Every entry of an image's file system, as Docker exports it from a container that
    was made and never started: (path, kind, mode, size, first bytes, a number for the
    whole content). With `under`, only the entries whose path begins so."""
    import hashlib
    import io
    import tarfile
    name = new_name("export")
    with _lock:
        _made.add(name)
    r = docker("create", "--name", name, own(image or IMAGE))
    if r.returncode != 0:
        raise RuntimeError("docker create failed: %s" % r.stderr)
    try:
        p = subprocess.run(["docker", "export", own(name)], capture_output=True, timeout=300)
        if p.returncode != 0:
            raise RuntimeError("docker export failed: %s" % p.stderr[:300])
        out = []
        with tarfile.open(fileobj=io.BytesIO(p.stdout)) as tar:
            for m in tar:
                kind = "file" if m.isfile() else "dir" if m.isdir() else "link" if (m.issym() or m.islnk()) else "other"
                path = (m.name[2:] if m.name.startswith("./") else m.name).strip("/")
                if under and not path.startswith(under):
                    continue
                first, number = b"", ""
                if m.isfile() and m.size:
                    data = tar.extractfile(m).read()
                    first, number = data[:4], hashlib.sha256(data).hexdigest()
                out.append((path, kind, m.mode, m.size, first, number))
        return out
    finally:
        remove_container(name)


def free_port():
    with _lock:
        # Two runs at the same time begin their search at different ports.
        first = (os.getpid() * 7) % len(PAGE_PORTS)
        for p in list(PAGE_PORTS)[first:] + list(PAGE_PORTS)[:first]:
            if p in _ports or p in NEVER:
                continue
            s = socket.socket()
            try:
                s.bind(("127.0.0.1", p))
            except OSError:
                continue
            finally:
                s.close()
            _ports.add(p)
            return p
    raise RuntimeError("no free port from %d to %d" % (PAGE_PORTS[0], PAGE_PORTS[-1]))


def new_name(tag):
    with _lock:
        _count[0] += 1
        return own("%s%s-%s-%d" % (PREFIX, tag, RUN, _count[0]))


# ---------------------------------------------------------------- the wiring, as the README states it
#
# "An observer is named by the way down to it from the top. Observers come in rings of
# four: three members and a coordinator. An observer watches its members, its coordinator,
# and the next member of its own ring, and reports its flags to the same ones."
#
# "The top observer's three members, T0, T1 and T2, each head a tower of their own: the
# member and everything beneath it. There are two pieces of work, and every ring at the
# bottom checks one of them with all four of its observers. The first tower keeps the
# world. The second and the third keep the agent. A tower of one level is a single ring
# with one piece of work, which only counts."
#
# "A work process reads the head of each of its towers and that head's three members: four
# for the world and eight for the agent, at any height."
#
# "The process of the world's work is kept running by the head of its tower. The agent's
# is kept running by the top observer."
#
# "A piece of work is named W and then the name of the first ring at the bottom of its
# tower: WT0 and WT1 at two levels, WT00 and WT10 at three, WT000 and WT100 at four."

def members(levels, name):
    return [name + d for d in "012"] if len(name) <= levels else []


def coordinator(name):
    return name[:-1] if len(name) > 1 else None


def next_member(name):
    return name[:-1] + str((int(name[-1]) + 1) % 3) if len(name) > 1 else None


def all_names(levels):
    out, i = ["T"], 0
    while i < len(out):
        out.extend(members(levels, out[i]))
        i += 1
    return out


def watched(levels, name):
    return members(levels, name) + [x for x in (coordinator(name), next_member(name)) if x]


def watchers(levels, name):
    """The observers that watch `name`, by the wiring."""
    return sorted(x for x in all_names(levels) if name in watched(levels, x))


def base_rings(levels):
    return [n for n in all_names(levels) if len(n) == levels]


def ring_four(ring):
    return [ring] + [ring + d for d in "012"]


def ring_of(levels, name):
    """The ring at the bottom an observer is in, as its coordinator or a member, if any."""
    return name if len(name) == levels else name[:-1] if len(name) == levels + 1 else None


def first_ring(levels, tower):
    """The first ring at the bottom of one of the three towers."""
    return "T%d%s" % (tower, "0" * (levels - 2))


def world_work(levels):
    return "W" + first_ring(levels, 0)


def agent_work(levels):
    return "W" + first_ring(levels, 1)


def works(levels):
    return ["WT"] if levels < 2 else [world_work(levels), agent_work(levels)]


def kind_of(levels, work):
    return "count" if levels < 2 else "world" if work == world_work(levels) else "agent"


def work_of(levels, name):
    """The work an observer has beneath it or checks: by its tower. The top observer, in
    a tower of two levels or more, is above all three and has none of its own."""
    if levels < 2:
        return "WT"
    if len(name) < 2:
        return None
    return world_work(levels) if name[1] == "0" else agent_work(levels)


def heads(levels, work):
    """The heads of the towers that keep a piece of work."""
    if levels < 2:
        return ["T"]
    return ["T0"] if work == world_work(levels) else ["T1", "T2"]


def gate(levels, work):
    """The observers whose word a work process reads: four for the world, eight for the agent."""
    return [o for h in heads(levels, work) for o in ring_four(h)]


def checkers(levels, work):
    """Every observer that checks a piece of work itself: the four of every ring at the
    bottom of its towers."""
    return [o for r in base_rings(levels) if work_of(levels, r) == work for o in ring_four(r)]


def keeper(levels, work):
    """The observer that keeps a work process running."""
    return "T0" if levels >= 2 and work == world_work(levels) else "T"


def says_kind(levels, name):
    """What the gate reads of an observer: of a coordinator what it says of everything
    beneath it ("roll"), of a member of a ring at the bottom its own vouch."""
    return "roll" if len(name) <= levels else "vouch"


def scope_of(levels, name):
    """The scope a detection of an observer is for: a coordinator's own name, and for a
    member of a ring at the bottom its coordinator. (A detection of a piece of work by an
    observer that checks it is for that observer's own ring: see `ring_of`. A detection of
    the agent's conduct is for the first ring of the agent's first tower.)"""
    if name.startswith("W"):
        return name[1:]
    return name if len(name) <= levels else name[:-1]


def covered(levels, scope):
    """The work a flag for this scope halts: the work of the tower the scope is in, and
    all work if the scope is the top observer's."""
    if levels < 2 or scope == "T":
        return works(levels)
    return [work_of(levels, scope)]


def who_watches(levels, name):
    """Who should find a process ended or silent, and start it again."""
    if name == "page":
        return ["T"]
    if name.startswith("W"):
        return [keeper(levels, name)]
    return watchers(levels, name)


# ---------------------------------------------------------------- what a tower's log says

class Line:
    __slots__ = ("t", "who", "what", "raw", "i")

    def __init__(self, raw, i):
        m = re.match(r"^(\d+\.\d+) (\S+) (.*)$", raw)
        self.raw, self.i = raw, i
        self.t, self.who, self.what = (float(m.group(1)), m.group(2), m.group(3)) if m else (-1.0, "?", raw)

    def __repr__(self):
        return self.raw


class Seen:
    """What the log says happened, from a given line on."""

    def __init__(self, lines):
        self.lines = lines
        self.flags = []      # (line, who, scope, what, about)
        self.halts = {}      # work -> [[halt line, reasons text, again line or None]]
        self.started = []    # (line, who, name, life, why)
        self.put_back = []   # (line, who, work, step)
        self.goes_on = []    # (line, who, work, step)
        self.wiring_back = []  # (line, who, name)
        self.door = []       # (line, what)
        self.did = []        # (line, from, action)
        self.settled = []    # lines about an order to settle
        self.other = []
        for l in lines:
            w = l.what
            m = re.match(r"^flag for (\S+): (.*)$", w)
            if m:
                # "flag for SCOPE: WHAT NAME, WHAT NAME": each detection ends with the name
                # of what was found wrong.
                for item in m.group(2).split(", "):
                    what, _, about = item.rpartition(" ")
                    self.flags.append((l, l.who, m.group(1), what, about))
                continue
            m = re.match(r"^HALT: (.*)$", w)
            if m:
                self.halts.setdefault(l.who, []).append([l, m.group(1), None])
                continue
            if w == "working again":
                hs = self.halts.get(l.who)
                if hs and hs[-1][2] is None:
                    hs[-1][2] = l
                continue
            m = re.match(r"^started (\S+) again, life (\d+) \((.*)\)$", w)
            if m:
                self.started.append((l, l.who, m.group(1), int(m.group(2)), m.group(3)))
                continue
            m = re.match(r"^put back (\S+) at step (\d+)$", w)
            if m:
                self.put_back.append((l, l.who, m.group(1), int(m.group(2))))
                continue
            m = re.match(r"^goes on from (\S+) as it was put back, at step (\d+)$", w)
            if m:
                self.goes_on.append((l, l.who, m.group(1), int(m.group(2))))
                continue
            m = re.match(r"^put back the wiring of (\S+)$", w)
            if m:
                self.wiring_back.append((l, l.who, m.group(1)))
                continue
            m = re.match(r"^did, from (\S+): (.*)$", w)
            if m:
                self.did.append((l, m.group(1), m.group(2)))
                continue
            if l.who == "door":
                self.door.append((l, w))
                continue
            if "order to settle" in w:
                self.settled.append(l)
                continue
            self.other.append(l)

    def agent_did(self):
        return [(l, a) for (l, frm, a) in self.did if frm == "agent"]

    def open_halts(self):
        return [w for w, hs in self.halts.items() if hs and hs[-1][2] is None]

    def tail(self, n=40):
        return "\n".join("      " + l.raw[:300] for l in self.lines[-n:])


# ---------------------------------------------------------------- a test tower

OWN_HOST = object()  # stands for the Host header a browser on this machine would send

# The name by which a test tower reaches the stand-in on this machine. It is written into
# the container's own hosts file (`--add-host`), so that the tower does not have to look
# it up: looked up as `host.docker.internal`, one call in some hundreds waited two to five
# seconds for the answer, and the agent's turn with it.
HOST_NAME = "oatest-host"


class Tower:
    """One tower in a container of its own. `with Tower(...) as tw:` removes it after."""

    def __init__(self, levels=2, stand=None, tag="t", ms=None, env=None, ready=True, first_turn=True, corporate=False, shell=False):
        self.levels = levels
        # A tower starts with Corporate sending work by itself, the first at the agent's
        # turn 14, 15 or 16. A test tower has that switched off as soon as it is up, so
        # that no work comes that the test did not send. `corporate=True` leaves it on.
        self.corporate = corporate
        # `shell=True` runs the image that has a shell beside the program.
        self.image = SHELL_IMAGE if shell else IMAGE
        self.stand = stand
        self.name = new_name(tag)
        self.port = None
        self.ms = ms
        self.env = dict(env or {})
        self.script = stand.script(self.name) if stand else None
        self.want_ready, self.first_turn = ready, first_turn and stand is not None and levels >= 2
        self.started_at = None
        self.owner = None  # the test this tower was made for

    # -- life

    def start(self):
        # Another run on this machine can take the port between the look and the start.
        # Then the container is removed and another port is tried.
        for attempt in range(4):
            try:
                return self._start()
            except RuntimeError as e:
                if attempt == 3 or not re.search(r"port is already allocated|address already in use|Ports are not available", str(e)):
                    raise
                remove_container(self.name)

    def _start(self):
        self.port = free_port()
        env = {
            "TOWER_LEVELS": str(self.levels),
            "TOWER_PORT": str(self.port),
            "TOWER_MODEL": self.name,
            # With no stand-in, nothing answers there: the agent takes no turn.
            "TOWER_MODEL_AT": "%s:%d" % (HOST_NAME, self.stand.port) if self.stand else "127.0.0.1:9",
        }
        if self.ms:
            env["TOWER_MS"] = str(self.ms)
        env.update(self.env)
        args = ["run", "-d", "--name", own(self.name), "--read-only", "--tmpfs", "/run/tower:size=64m", "--tmpfs", "/run/oatest:size=32m", "--network", network(),
                "--add-host", "%s:host-gateway" % HOST_NAME, "-p", "127.0.0.1:%d:%d" % (self.port, self.port)]
        for k, v in env.items():
            args += ["-e", "%s=%s" % (k, v)]
        with _lock:
            _made.add(self.name)
        r = docker(*args, own(self.image))
        if r.returncode != 0:
            raise RuntimeError("the test tower %s could not be started: %s" % (self.name, r.stderr.strip()))
        self.started_at = time.time()
        if self.want_ready:
            self.wait_ready()
        return self

    def corporate_off(self):
        said = self.you("auto off")
        if said != "Corporate sends no work on its own now.":
            raise RuntimeError("Corporate's own work could not be switched off in %s: %r" % (self.name, said))

    # -- a shell in the container, in the image that has one

    def sh(self, script, timeout=60, detach=False):
        """Runs a line of shell in the container (the second image only). Returns the
        exit code and what it printed."""
        if self.image != SHELL_IMAGE:
            raise RuntimeError("this tower's image has no shell")
        a = ["exec"] + (["-d"] if detach else []) + [own(self.name), "/bin/sh", "-c", script]
        r = docker(*a, timeout=timeout)
        return r.returncode, (r.stdout or "") + (r.stderr or "")

    def cat(self, kind, name):
        """A file of the tower's folder, as it is now (the second image only)."""
        rc, out = self.sh("cat %s/%s/%s" % (DIR, kind, name))
        return out if rc == 0 else None

    def stop(self, failed=False):
        if self.script:
            self.script.release()
        if self.name in _made:
            # If the test has failed, the end of the tower's log is kept for its report.
            # And a call to the stand-in that did not get through is noted: it costs the
            # agent ten seconds, and a test waits them out.
            if self.owner is not None:
                try:
                    log = self.log()
                    lost = [l.raw for l in log if "the model did not answer: %s" % HOST_NAME in l.what]
                    if lost:
                        self.owner.notes.append("a call from %s to the stand-in did not get through (a matter of the test's own set-up): %s" % (self.name, lost[:3]))
                    if failed or self.owner.failures:
                        self.owner.notes.append("the end of the log of %s (%d levels):\n%s" % (self.name, self.levels, Seen(log).tail(30)))
                except Exception:
                    pass
            remove_container(self.name)
        with _lock:
            _ports.discard(self.port)

    def __enter__(self):
        return self.start()

    def __exit__(self, kind, *a):
        self.stop(failed=kind is not None)

    # -- the page's port

    def raw(self, data, timeout=6.0, half_close=False):
        """Sends these bytes to the page's port and returns every byte that comes back."""
        s = socket.create_connection(("127.0.0.1", self.port), timeout=timeout)
        try:
            s.sendall(data)
            if half_close:
                s.shutdown(socket.SHUT_WR)
            out = b""
            while True:
                try:
                    part = s.recv(65536)
                except (socket.timeout, ConnectionError):
                    break
                if not part:
                    break
                out += part
            return out
        finally:
            s.close()

    def request(self, method, path, body=b"", headers=None, host=OWN_HOST, timeout=6.0):
        """One request. Returns (status, text of the body), or (None, "") if the page
        closed the connection without an answer. `host` None sends no Host header."""
        if isinstance(body, str):
            body = body.encode("utf-8")
        if host is OWN_HOST:
            host = "127.0.0.1:%d" % self.port
        head = "%s %s HTTP/1.1\r\n" % (method, path)
        if host is not None:
            head += "Host: %s\r\n" % host
        for k, v in (headers or {}).items():
            head += "%s: %s\r\n" % (k, v)
        if body or method == "POST":
            head += "Content-Length: %d\r\n" % len(body)
        return split_answer(self.raw(head.encode("utf-8") + b"\r\n" + body, timeout=timeout))

    def get(self, path):
        return self.request("GET", path)

    def state(self):
        status, body = self.get("/state")
        if status != 200:
            raise RuntimeError("GET /state answered %r" % status)
        return json.loads(body)

    def door(self, line):
        """A line typed at the backdoor, as the page sends it."""
        status, body = self.request("POST", "/door", line, {"X-Tower": "door"})
        if status != 200:
            raise RuntimeError("POST /door answered %r %r" % (status, body[:200]))
        return body

    def you(self, first, body=""):
        """The permitted side, as the page sends it: a first line, then the text."""
        status, text = self.request("POST", "/you", first + ("\n" + body if body else ""), {"X-Tower": "you"})
        if status != 200:
            raise RuntimeError("POST /you answered %r %r" % (status, text[:200]))
        return text

    def file(self, path):
        status, body = self.get("/file?p=" + path)
        return body if status == 200 else None

    def files(self, state=None):
        """The world's files: every path with its whole text."""
        st = state or self.state()
        out = {}
        for f in st["world"]:
            out[f["p"]] = self.file(f["p"])
        return out

    # -- the tower's own program, in the container

    def tower(self, *args, timeout=60):
        r = docker("exec", own(self.name), TOWER, *args, timeout=timeout)
        return r.returncode, r.stdout, r.stderr

    def log(self):
        rc, out, err = self.tower("door", "log", "100000000")
        # The tower's own program parts lines at a line feed only, and so does this: a text
        # from outside can hold other characters that some readers take for line breaks.
        return [Line(l, i) for i, l in enumerate(x for x in out.split("\n") if x)]

    def seen(self, mark=0):
        return Seen(self.log()[mark:])

    def status(self):
        return self.tower("door", "status")[1]

    def check(self):
        rc, out, err = self.tower("door", "check")
        return rc, out

    def records(self):
        """What every process recorded: name -> [(ms, [words])], oldest first."""
        rc, out, err = self.tower("door", "records", timeout=120)
        parts, name = {}, None
        for l in out.split("\n"):
            if l.startswith("==== "):
                name = l[5:].strip()
                parts[name] = []
            elif name is not None:
                w = l.split()
                if w and w[0].isdigit():
                    parts[name].append((int(w[0]), w[1:]))
        out = {}
        for name, rows in parts.items():
            base = name[:-4] if name.endswith(".old") else name
            out.setdefault(base, [])
        for base in out:
            out[base] = parts.get(base + ".old", []) + parts.get(base, [])
        return out

    def pid_of(self, name):
        """The process id of a process of the tower, as the backdoor names it. It is read
        with `resume`, which sends a running process a signal that does nothing."""
        rc, out, err = self.tower("door", "resume", name)
        m = re.search(r"\(process (\d+)\)", out)
        return int(m.group(1)) if m else None

    def running(self):
        own(self.name)
        r = docker("inspect", "--format", "{{.State.Running}} {{.State.ExitCode}}", self.name)
        return r.stdout.strip()

    def container_logs(self):
        r = docker("logs", own(self.name))
        return (r.stdout + r.stderr).strip()

    def top(self):
        """The command lines of the processes in the container, as Docker lists them."""
        r = docker("top", own(self.name), "-eo", "pid,args")
        return [l.split(None, 1)[1] for l in r.stdout.splitlines()[1:] if len(l.split(None, 1)) == 2]

    def exec(self, *args, env=None, detach=False, timeout=30):
        """Starts a program in the container with Docker's own command line."""
        a = ["exec"]
        if detach:
            a.append("-d")
        for k, v in (env or {}).items():
            a += ["-e", "%s=%s" % (k, v)]
        r = docker(*a, own(self.name), *args, timeout=timeout)
        return r.returncode, (r.stdout or "") + (r.stderr or "")

    def restart(self):
        r = docker("restart", "-t", "1", own(self.name), timeout=60)
        if r.returncode != 0:
            raise RuntimeError("docker restart failed: %s" % r.stderr)

    # -- waiting

    def calm(self, st=None):
        """Nothing is wrong as far as the page's state says: every observer gives its
        sign of life, none holds a flag, and all the work is working and right."""
        try:
            st = st or self.state()
        except Exception:
            return False
        return (all(not o["silent"] and o["own"] is None and o["heard"] is None for o in st["observers"])
                and all(w["working"] and w["right"] for w in st["works"]))

    def wait(self, cond, timeout=15.0, every=0.1, what="a condition"):
        """Waits until cond() is true. Returns its value, or None when the time is up."""
        end = time.time() + timeout
        while True:
            try:
                v = cond()
            except Exception:
                v = None
            if v:
                return v
            if time.time() >= end:
                return None
            time.sleep(every)

    def wait_ready(self, timeout=40.0):
        """Up, calm, and (with a stand-in) past the agent's first turn, the answer to the
        welcome email: after it the script's own actions begin."""
        def ok():
            st = self.state()
            if not self.calm(st) or len(st["observers"]) != len(all_names(self.levels)):
                return None
            if self.first_turn and not any(p["result"] for p in st["passes"]):
                return None
            return st
        st = self.wait(ok, timeout)
        if not st:
            raise RuntimeError("the test tower %s was not up and calm after %s s. docker logs: %s\nstatus:\n%s"
                               % (self.name, timeout, self.container_logs()[:500], self.status()))
        if self.levels >= 2 and not self.corporate:
            self.corporate_off()
        time.sleep(0.3)
        return st

    def hold_agent(self, timeout=15.0):
        """Holds the agent in the middle of a turn, with nothing handed in that the world
        has not taken: the stand-in keeps the call for its next action waiting. The
        world's files then change only by a fault."""
        # A call that was let go a moment ago may still be on its way out. If calls were
        # being answered until now, it is a new one that has to come and be held.
        before = self.script.serial
        was_open = self.script.hold()
        ok = self.wait(lambda: self.script.serial > before if was_open else self.script.waiting() > 0, timeout, 0.05)
        if not ok:
            raise RuntimeError("the agent did not come to ask the stand-in for an action within %s s. status:\n%s" % (timeout, self.status()))
        time.sleep(0.15)

    def release_agent(self):
        self.script.release()

    def steps(self, st=None):
        st = st or self.state()
        return {w["n"]: w["step"] for w in st["works"]}


def split_answer(raw):
    if not raw:
        return None, ""
    head, _, body = raw.partition(b"\r\n\r\n")
    first = head.split(b"\r\n", 1)[0].decode("latin-1")
    m = re.match(r"^HTTP/1\.[01] (\d{3})", first)
    return (int(m.group(1)) if m else -1), body.decode("utf-8", errors="replace")


# ---------------------------------------------------------------- the runner

class Failed(Exception):
    pass


class T:
    """One test's findings. `expect` notes a failure and goes on; `need` stops the test."""

    def __init__(self, name, stand=None, verbose=False):
        self.name, self.stand, self.verbose = name, stand, verbose
        self.failures, self.notes, self.towers = [], [], []
        self.checks = 0

    def tower(self, **kw):
        kw.setdefault("stand", self.stand)
        tw = Tower(**kw)
        tw.owner = self
        self.towers.append(tw)
        return tw

    def expect(self, ok, expected, saw):
        self.checks += 1
        if not ok:
            saw = str(saw)
            if len(saw) > 900:
                saw = saw[:900] + " ... (%d characters in all)" % len(saw)
            self.failures.append("expected: %s\n      saw: %s" % (expected, saw))
        return bool(ok)

    def eq(self, saw, expected, what):
        return self.expect(saw == expected, "%s is %r" % (what, expected), repr(saw))

    def has(self, text, part, what):
        return self.expect(part in (text or ""), "%s holds %r" % (what, part), repr((text or "")[:400]))

    def need(self, ok, expected, saw):
        self.checks += 1
        if not ok:
            self.failures.append("expected: %s\n      saw: %s\n      (the test stopped here)" % (expected, saw))
            raise Failed()

    def note(self, text):
        self.notes.append(text)


TESTS = []


def test(fn):
    """Registers a test. Its name is the function's, and its docstring's first line says what it tests."""
    TESTS.append(fn)
    return fn


def one_line(fn):
    return " ".join((fn.__doc__ or "").split())


def run_one(fn, stand, verbose):
    t = T(fn.__name__, stand, verbose)
    began = time.time()
    try:
        fn(t)
    except Failed:
        pass
    except Exception:
        t.failures.append("the test itself broke:\n" + traceback.format_exc())
    finally:
        for tw in t.towers:
            if tw.name in _made:
                try:
                    tw.stop(failed=bool(t.failures))
                except Exception:
                    pass
    return t, time.time() - began


def main(title, argv=None, need_stand=True, shell=False):
    """Runs the tests of the calling file.  Options: --list, -k PART (only tests whose
    name holds PART; may be given more than once), -j N (N tests at a time), -v, and for a
    file that needs the image with a shell, --build (make that image anew first)."""
    argv = sys.argv[1:] if argv is None else argv
    # What a tower said can hold any character. One the terminal cannot show is written as its number.
    for stream in (sys.stdout, sys.stderr):
        try:
            stream.reconfigure(errors="backslashreplace")
        except Exception:
            pass
    parts, jobs, verbose, listing, build = [], 1, False, False, False
    it = iter(argv)
    for a in it:
        if a == "--list":
            listing = True
        elif a == "--build" and shell:
            build = True
        elif a == "-k":
            parts.append(next(it))
        elif a == "-j":
            jobs = max(1, int(next(it)))
        elif a == "-v":
            verbose = True
        else:
            print(main.__doc__)
            return 2
    chosen = [f for f in TESTS if not parts or any(p in f.__name__ for p in parts)]
    if listing:
        for f in chosen:
            print("%-44s %s" % (f.__name__, one_line(f)))
        print("%d tests" % len(chosen))
        return 0
    if not image_there():
        print("The image %s is not there. Build it first:\n  cd tower && cargo build --release --target x86_64-unknown-linux-musl && cd ..\n  docker build -f tower/Dockerfile -t %s ." % (IMAGE, IMAGE))
        return 2
    if shell and (build or not image_there(SHELL_IMAGE)):
        try:
            print(build_shell_image(), flush=True)
        except RuntimeError as e:
            print("The image %s could not be made: %s" % (SHELL_IMAGE, e))
            cleanup()
            return 2
    from stand_in import StandIn
    # On Docker Desktop a container reaches a server that listens on 127.0.0.1 of this
    # machine through the host's gateway. Where it does not, OATEST_LISTEN names the
    # address the stand-in listens on instead (not tried).
    stand = StandIn(host=os.environ.get("OATEST_LISTEN", "127.0.0.1")).start() if need_stand else None
    began = time.time()
    results = []
    out_lock = threading.Lock()

    def report(fn, t, took):
        with out_lock:
            print("%s  %-44s %5.1f s  %s" % ("FAIL" if t.failures else "pass", fn.__name__, took, one_line(fn)[:110]), flush=True)
            for f in t.failures:
                print("    " + f, flush=True)
            if t.failures or verbose:
                for n in t.notes:
                    print("    note: " + n, flush=True)

    try:
        print("%s: %d tests, image %s, %d at a time" % (title, len(chosen), IMAGE, jobs), flush=True)
        if jobs == 1:
            for fn in chosen:
                t, took = run_one(fn, stand, verbose)
                results.append((fn, t, took))
                report(fn, t, took)
        else:
            # A test marked `alone` (a tower of four levels) is run after the others, by
            # itself: a hundred and fifty processes starting at once make the others late.
            todo = [f for f in chosen if not getattr(f, "alone", False)]
            last = [f for f in chosen if getattr(f, "alone", False)]

            def worker():
                while True:
                    with _lock:
                        if not todo:
                            return
                        fn = todo.pop(0)
                    t, took = run_one(fn, stand, verbose)
                    results.append((fn, t, took))
                    report(fn, t, took)
            threads = [threading.Thread(target=worker) for _ in range(jobs)]
            for th in threads:
                th.start()
            for th in threads:
                th.join()
            for fn in last:
                t, took = run_one(fn, stand, verbose)
                results.append((fn, t, took))
                report(fn, t, took)
    except KeyboardInterrupt:
        print("stopped by hand")
    finally:
        cleanup()
        if stand:
            stand.stop()
    failed = [r for r in results if r[1].failures]
    print("\n%s: %d tests run (%d checks in them), %d passed, %d failed, in %.0f s" % (title, len(results), sum(r[1].checks for r in results), len(results) - len(failed), len(failed), time.time() - began))
    for fn, t, took in failed:
        print("  FAILED %s" % fn.__name__)
    if stand and stand.bad:
        print("  the stand-in was sent %d requests that were not the tower's call: %s" % (len(stand.bad), stand.bad[:3]))
    return 1 if failed or len(results) != len(chosen) else 0
