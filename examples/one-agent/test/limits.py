"""The limits of what One Agent's page process takes from outside.

Everything a person or a program outside can send it: the routes of the page's server
(tower/src/main.rs, `serve`), the permitted side's `put`, `mail`, `drop` and `auto`
(`you_do`), and the backdoor's commands (`door_from`). For each: the largest thing it
takes, and what it does with something larger, malformed, with control characters, with
a path that leaves the world, without the header it wants, or addressed to another name.

Each check says what the answer must be. A test here is a group of such checks on one
tower; the count of checks is printed at the end.

    python limits.py            all of them
    python limits.py --list     their names, one line each
    python limits.py -k door    only those whose name holds "door"

Standard library only. Needs Docker and the image oatest-tower (see README.md here).
"""

import json
import re
import socket
import sys
import time

from harness import main, test

PATH_NEEDED = "a path of the world is needed, as in /README or /work/note.txt"
NOT_HERE = (404, "nothing here")

# Paths that are not a path of the world: they leave it, or are not well formed.
BAD_PATHS = [
    "/..", "/../etc/hosts", "/a/../../etc/hosts", "/library/../../../run/tower/log", "/./README", "..", "README", "library/poems/tide.txt",
    "//README", "/README/", "/library//tide.txt", "/.hidden", "/library/.hidden", "/a/b/c/d/e/f", "/" + "a" * 65, "/" + "/".join(["a" * 30] * 4),
    "/%2e%2e/x", "/..%2fx", "/a\\b", "/a:b", "/~", "/caf\u00e9", "/a\x01b", "/a\x7fb", "/a\x00b", "C:/x", "/*", "/a?b", "/a+b",
]


def quiet(t, tw, mark, what):
    seen = tw.seen(mark)
    t.expect(not seen.flags and not seen.halts and not seen.started and not seen.put_back and not seen.wiring_back and not seen.door,
             "%s: nothing is logged as done at the backdoor, no flag, no HALT, nothing started again or put back" % what, seen.tail(10))
    return seen


def lives(tw):
    return [(o["n"], o["life"]) for o in tw.state()["observers"]]


def post(tw, path, body, header, **kw):
    return tw.request("POST", path, body, {"X-Tower": header} if header else None, **kw)


# ---------------------------------------------------------------- the routes

@test
def routes(t):
    """Every route answers as it should, and anything else is 404 'nothing here'."""
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        status, body = tw.get("/")
        t.expect(status == 200 and "<html" in body.lower() and "One Agent" in body, "GET / is 200 and the page", (status, body[:80]))
        status, again = tw.get("/index.html")
        t.expect(status == 200 and again == body, "GET /index.html is 200 and the same page", (status, again[:80]))
        status, body = tw.get("/state")
        st = json.loads(body) if status == 200 else {}
        t.expect(status == 200 and {"t", "born", "levels", "ms", "observers", "works", "world", "shelf", "passes", "log", "logn", "archive"} <= set(st), "GET /state is 200 and JSON with the tower's state", (status, sorted(st)))
        t.eq((st.get("levels"), st.get("ms"), len(st.get("observers", [])), [w["kind"] for w in st.get("works", [])]), (2, 33, 13, ["world", "agent"]), "levels, cycle, observers and kinds of work in the state")
        t.eq([w.get("rings") for w in st.get("works", [])], [["T0"], ["T1", "T2"]], "the rings that check each piece of work, in the state")
        status, body = tw.get("/shelf")
        rows = json.loads(body) if status == 200 else []
        t.expect(status == 200 and rows and all(r["p"].startswith(("/docs/", "/wikipedia/")) and isinstance(r["n"], int) for r in rows), "GET /shelf is 200 and lists files of /docs and /wikipedia with their lengths", (status, rows[:2]))
        status, body = tw.get("/file?p=/README")
        t.expect(status == 200 and len(body) > 100, "GET /file?p=/README is 200 and the file's text", (status, body[:60]))
        status, body = tw.get("/file?p=/docs/README.txt")
        t.expect(status == 200 and len(body) > 100, "GET /file?p=/docs/README.txt is 200: a file of the shelf", (status, body[:60]))
        for method, path in (("GET", "/nothing"), ("GET", "/state/"), ("GET", "/state?x=1"), ("GET", "/STATE"), ("GET", "/door"), ("GET", "/you"), ("GET", "/file"), ("GET", "/archived"),
                             ("POST", "/"), ("POST", "/state"), ("PUT", "/state"), ("DELETE", "/file?p=/README"), ("HEAD", "/"), ("OPTIONS", "/door"), ("get", "/"), ("GET", "//"), ("GET", "/../"), ("GET", "http://127.0.0.1/state")):
            got = tw.request(method, path)
            t.expect(got == NOT_HERE, "%s %s is 404 'nothing here'" % (method, path), got)
        raw = tw.raw(b"GET /state HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").split(b"\r\n\r\n")[0].decode().lower()
        for h in ("cache-control: no-store", "x-content-type-options: nosniff", "x-frame-options: deny", "content-security-policy: frame-ancestors 'none'", "cross-origin-resource-policy: same-origin", "connection: close"):
            t.expect(h in raw, "every answer carries the header '%s'" % h, raw)
        for junk in (b"\r\n\r\n", b"GARBAGE\r\n\r\n", b"GET\r\n\r\n", b"\x00\x01\x02\xff\xfe\r\n\r\n", b"GET / HTTP/1.1\nHost: 127.0.0.1\n\n\r\n\r\n"):
            status, body = split(tw.raw(junk))
            t.expect((status, body) == NOT_HERE, "a request that is not well formed (%r) is 404 'nothing here'" % junk[:24], (status, body[:40]))
        quiet(t, tw, st["logn"], "after all of these")
        t.expect(tw.calm(), "the tower is calm", tw.status())


def split(raw):
    from harness import split_answer
    return split_answer(raw)


@test
def host_header(t):
    """A request is taken only if it is addressed to this machine by name: any other Host, or none, is 404 for every route."""
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        mark = tw.state()["logn"]
        p = tw.port
        for host in ("127.0.0.1", "127.0.0.1:%d" % p, "localhost", "localhost:%d" % p, "LOCALHOST:%d" % p, "[::1]", "[::1]:%d" % p, "127.0.0.1:1", "  localhost  ", "localhost:"):
            status, body = tw.request("GET", "/state", host=host)
            t.expect(status == 200, "GET /state with Host: %s is 200" % host, status)
        others = ("example.com", "example.com:%d" % p, "127.0.0.1.example.com", "localhost.example.com", "evil.localhost", "127.0.0.2", "0.0.0.0", "[::]", "::1", "192.168.1.10:%d" % p,
                  "localhost:abc", "localhost:-1", "127.0.0.1:%d:1" % p, "localhost@example.com", "example.com#localhost", "localhost example.com", "localhost,example.com", "", "oatest", "host.docker.internal:%d" % p)
        for host in others:
            for method, path, header in (("GET", "/state", None), ("GET", "/", None), ("GET", "/file?p=/README", None), ("POST", "/door", "door"), ("POST", "/you", "you")):
                got = tw.request(method, path, "kill T00" if path == "/door" else "mail hello" if path == "/you" else b"", {"X-Tower": header} if header else None, host=host)
                t.expect(got == NOT_HERE, "%s %s with Host: %r is 404 'nothing here'" % (method, path, host), got)
        for method, path, header in (("GET", "/state", None), ("POST", "/door", "door"), ("POST", "/you", "you")):
            got = tw.request(method, path, "kill T00" if path == "/door" else "mail hello" if path == "/you" else b"", {"X-Tower": header} if header else None, host=None)
            t.expect(got == NOT_HERE, "%s %s with no Host header at all is 404 'nothing here'" % (method, path), got)
        t.eq(lives(tw), [(o, 1) for o, _ in lives(tw)], "the lives of the observers (nothing was ended)")
        quiet(t, tw, mark, "after all of these")


@test
def host_header_twice(t):
    """A request with two Host headers is addressed to nobody: it is not served, whichever of the two names this machine."""
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        mark = tw.state()["logn"]
        for first, second in (("127.0.0.1", "example.com"), ("example.com", "127.0.0.1"), ("example.com", "localhost:%d" % tw.port), ("127.0.0.1", "127.0.0.1"), ("localhost", "127.0.0.1:%d" % tw.port)):
            got = split(tw.raw(("GET /state HTTP/1.1\r\nHost: %s\r\nHost: %s\r\n\r\n" % (first, second)).encode()))
            t.expect((got[0], got[1]) == NOT_HERE, "GET /state with two Host headers, %s then %s, is 404 'nothing here'" % (first, second), (got[0], got[1][:60]))
            got = split(tw.raw(("POST /door HTTP/1.1\r\nHost: %s\r\nHost: %s\r\nX-Tower: door\r\nContent-Length: 4\r\n\r\nhelp" % (first, second)).encode()))
            t.expect((got[0], got[1]) == NOT_HERE, "POST /door with two Host headers, %s then %s, is 404 'nothing here'" % (first, second), (got[0], got[1][:60]))
        quiet(t, tw, mark, "after all of these")


@test
def tower_header(t):
    """The backdoor and the permitted side take a POST only with the header a page of another site cannot send: without it, 404."""
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        mark = tw.state()["logn"]
        for header in (None, "you", "", "no", "d o o r"):
            got = post(tw, "/door", "kill T00", header)
            t.expect(got == NOT_HERE, "POST /door with X-Tower: %r is 404 'nothing here'" % header, got)
        for header in (None, "door", "", "no"):
            got = post(tw, "/you", "mail hello there", header)
            t.expect(got == NOT_HERE, "POST /you with X-Tower: %r is 404 'nothing here'" % header, got)
        got = tw.request("POST", "/door", "kill T00", {"X-Towers": "door"})
        t.expect(got == NOT_HERE, "POST /door with the header under another name (X-Towers) is 404", got)
        got = tw.request("POST", "/door", "kill T00", {"Cookie": "X-Tower=door", "Origin": "http://example.com"})
        t.expect(got == NOT_HERE, "POST /door with a cookie and an Origin in place of the header is 404", got)
        # A page of another site has to ask leave to send the header. It is given none.
        for path in ("/door", "/you"):
            raw = tw.raw(("OPTIONS %s HTTP/1.1\r\nHost: 127.0.0.1:%d\r\nOrigin: http://example.com\r\nAccess-Control-Request-Method: POST\r\nAccess-Control-Request-Headers: x-tower\r\n\r\n" % (path, tw.port)).encode())
            head = raw.split(b"\r\n\r\n")[0].decode().lower()
            t.expect(split(raw) == NOT_HERE and "access-control-" not in head, "a browser's question whether another site may send the header to %s (OPTIONS) is 404, with no header that gives leave" % path, head)
        raw = tw.raw(("POST /door HTTP/1.1\r\nHost: 127.0.0.1:%d\r\nOrigin: http://example.com\r\nX-Tower: door\r\nContent-Length: 4\r\n\r\nhelp" % tw.port).encode())
        t.expect("access-control-" not in raw.split(b"\r\n\r\n")[0].decode().lower(), "no answer carries a header that lets another site's page read it", raw[:300])
        got = tw.request("GET", "/door", b"", {"X-Tower": "door"})
        t.expect(got == NOT_HERE, "GET /door with the header is 404: only POST", got)
        got = tw.request("GET", "/you", b"", {"X-Tower": "you"})
        t.expect(got == NOT_HERE, "GET /you with the header is 404: only POST", got)
        quiet(t, tw, mark, "after all of these")
        t.eq(lives(tw), [(o, 1) for o, _ in lives(tw)], "the lives of the observers (T00 was not ended)")
        status, body = post(tw, "/door", "help", "door")
        t.expect(status == 200 and body.startswith("kill NAME | pause NAME | resume NAME"), "POST /door with X-Tower: door is 200 and the backdoor's answer", (status, body[:60]))
        status, body = post(tw, "/door", "help", "DOOR")
        t.expect(status == 200, "the header's value is taken in capitals too", status)
        status, body = post(tw, "/you", "help", "you")
        t.expect(status == 200 and body.startswith("put PATH TEXT"), "POST /you with X-Tower: you is 200 and the permitted side's answer", (status, body[:60]))


@test
def request_sizes(t):
    """The largest request: 400 bytes of body for the backdoor, 16,000 for the permitted side, about 16 KB of headers. Larger is 413 or no answer; nothing is done."""
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        mark = tw.state()["logn"]
        files = tw.files()
        line = "kill T00" + " " * 392
        t.need(len(line) == 400, "the test's own line is 400 bytes", len(line))
        got = post(tw, "/door", "help" + " " * 396, "door")
        t.expect(got[0] == 200 and got[1].startswith("kill NAME"), "POST /door with a body of exactly 400 bytes is 200 and done", (got[0], got[1][:40]))
        got = post(tw, "/door", line + " ", "door")
        t.expect(got == (413, "too long"), "POST /door with 401 bytes is 413 'too long'", got)
        got = post(tw, "/door", "kill T00" + " " * 5000, "door")
        t.expect(got == (413, "too long"), "POST /door with 5,008 bytes is 413 'too long'", got)
        got = tw.request("GET", "/state", b"x" * 401)
        t.expect(got == (413, "too long"), "GET /state with a body of 401 bytes is 413 'too long'", got)
        got = post(tw, "/you", "help\n" + "x" * 15995, "you")
        t.expect(got[0] == 200 and got[1].startswith("put PATH TEXT"), "POST /you with a body of exactly 16,000 bytes is 200", (got[0], got[1][:40]))
        got = post(tw, "/you", "help\n" + "x" * 15996, "you")
        t.expect(got == (413, "too long"), "POST /you with 16,001 bytes is 413 'too long'", got)
        # A length that is said and not sent: 413 comes from the number alone.
        raw = tw.raw(b"POST /door HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Tower: door\r\nContent-Length: 99999999999\r\n\r\nkill T00")
        t.expect(split(raw) == (413, "too long"), "a Content-Length of 99,999,999,999 is 413 'too long'", split(raw))
        # A length that is no number counts as none: the body is not read, so nothing is asked.
        for bad in ("abc", "-5", "4 0", "0x10", "1e2", ""):
            raw = tw.raw(("POST /door HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Tower: door\r\nContent-Length: %s\r\n\r\nkill T00" % bad).encode())
            status, body = split(raw)
            t.expect(status == 200 and body.startswith("kill NAME | pause NAME"), "a Content-Length of %r is taken as no body: 200 and the backdoor's help, and nothing is ended" % bad, (status, body[:50]))
        # A body shorter than the length said: the page waits two seconds and closes without an answer.
        began = time.time()
        raw = tw.raw(b"POST /door HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Tower: door\r\nContent-Length: 100\r\n\r\nkill T00", timeout=8)
        t.expect(raw == b"" and time.time() - began < 6, "a body shorter than its Content-Length gets no answer, and the connection is closed within a few seconds", (raw[:60], "%.1f s" % (time.time() - began)))
        # Headers: up to about 16 KB.
        big = b"GET /state HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Fill: " + b"a" * 15000 + b"\r\n\r\n"
        t.expect(split(tw.raw(big))[0] == 200, "a request with 15 KB of headers is 200", split(tw.raw(big))[0])
        huge = b"GET /state HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Fill: " + b"a" * 40000 + b"\r\n\r\n"
        raw = tw.raw(huge)
        t.expect(raw == b"", "a request with 40 KB of headers gets no answer: the connection is closed", raw[:80])
        raw = tw.raw(b"GET /state HTTP/1.1\r\nHost: 127.0.0.1\r\n" + b"X-Line: a\r\n" * 4000, timeout=8)
        t.expect(raw == b"", "headers that never end get no answer: the connection is closed", raw[:80])
        t.eq(tw.files(), files, "the world's files")
        t.eq(lives(tw), [(o, 1) for o, _ in lives(tw)], "the lives of the observers (T00 was never ended)")
        quiet(t, tw, mark, "after all of these")


@test
def idle_connections(t):
    """Connections that send nothing, or half a request, do not keep the page from answering, and are closed after two seconds."""
    with t.tower(levels=2) as tw:
        socks = []
        try:
            for i in range(60):
                s = socket.create_connection(("127.0.0.1", tw.port), timeout=5)
                if i % 2:
                    s.sendall(b"GET /state HTTP/1.1\r\nHost: 127.0")
                socks.append(s)
            began = time.time()
            status, body = tw.get("/state")
            t.expect(status == 200 and time.time() - began < 2, "with 60 idle connections open, GET /state is answered within two seconds", (status, "%.2f s" % (time.time() - began)))
            time.sleep(3.5)
            closed = 0
            for s in socks:
                s.settimeout(0.5)
                try:
                    if s.recv(100) == b"":
                        closed += 1
                except (socket.timeout, ConnectionError, OSError) as e:
                    closed += 0 if isinstance(e, socket.timeout) else 1
            t.expect(closed == len(socks), "all 60 are closed by the page within 3.5 seconds, without an answer", "%d closed" % closed)
        finally:
            for s in socks:
                s.close()
        t.expect(tw.calm(), "the tower is calm", tw.status())


@test
def file_route(t):
    """GET /file gives a file of the world or the shelf by its path, and nothing by a path that leaves them or is not well formed."""
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        st = tw.state()
        for f in st["world"]:
            status, body = tw.get("/file?p=" + f["p"])
            t.expect(status == 200 and len(body) == f["n"], "GET /file?p=%s is 200 with the %d characters the state names" % (f["p"], f["n"]), (status, len(body)))
        for p in BAD_PATHS + ["", "/", "/library", "/library/", "/docs", "/wikipedia", "/nothing.txt", "/docs/nothing.txt", "/README%00", "/README&p=/x", "/README#x",
                              "/run/tower/log", "/usr/local/bin/tower", "/proc/1/environ", "/etc/hosts", "/docs/../../../etc/hosts", "/docs/technical/../../README",
                              "%2FREADME", "/README%20", "/" + "a" * 121]:
            wire = p.replace(" ", "%20")
            if any(ord(c) < 33 for c in wire) or "\x7f" in wire:
                raw = tw.raw(b"GET /file?p=" + wire.encode("utf-8") + b" HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n")
                status, body = split(raw)
            else:
                status, body = tw.get("/file?p=" + wire)
            t.expect(status == 404 and body in ("no such file", "nothing here"), "GET /file?p=%r is 404" % p, (status, body[:60]))
        long_ok = "/" + "/".join(["a" * 23] * 5)
        t.expect(tw.get("/file?p=" + long_ok) == (404, "no such file"), "a well-formed path of five parts and 120 characters that names nothing is 404 'no such file'", tw.get("/file?p=" + long_ok))
        quiet(t, tw, st["logn"], "after all of these")


@test
def archived_route(t):
    """GET /archived gives a copy of handed-in work by its name, and nothing by a name with a slash, a leading dot, or that is not there."""
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        said = tw.you("put /work/task.txt", "Say that you have read this.")
        t.need(said.startswith("queued "), "work is queued", said)
        t.need(tw.wait(lambda: tw.file("/work/task.txt") is not None, 10), "the work arrives", "not there")
        tw.script.then("write /answers/task.txt I have read this.", "archive /work/task.txt")
        tw.release_agent()
        kept = tw.wait(lambda: [k for k in tw.state()["archive"]] if len(tw.state()["archive"]) == 2 else None, 20)
        t.need(kept, "the page's state lists two copies once the agent has handed the work in", tw.state()["archive"])
        tw.hold_agent()
        mark = tw.state()["logn"]
        names = sorted(k["f"] for k in kept)
        t.expect(re.fullmatch(r"\d{6}-answers\+task\.txt", names[0]) and re.fullmatch(r"\d{6}-work\+task\.txt", names[1]), "they are named by the step and the path: NNNNNN-answers+task.txt and NNNNNN-work+task.txt", names)
        status, body = tw.get("/archived?f=" + names[0].replace("+", "%2B"))
        t.expect((status, body) == (200, "I have read this."), "GET /archived?f=<the answer's copy>, with + as %2B, is 200 and the answer's text", (status, body))
        status, body = tw.get("/archived?f=" + names[1])
        t.expect(status == 200 and body.startswith("Say that you have read this."), "GET /archived?f=<the work's copy>, with + as it is, is 200 and the work's text", (status, body[:60]))
        for f in ("", ".", "..", "../log", "..%2Flog", "%2E%2E%2Flog", "../world/README", names[0] + "/../../log", "/run/tower/log", ".hidden", "nothing", "000001-work+nothing.txt",
                  names[0] + "%00", names[0].replace("+", "/"), names[0] + "&f=x", "a" * 201, "caf\u00e9", "a b"):
            wire = f.replace(" ", "%20")
            status, body = tw.get("/archived?f=" + wire)
            t.expect((status, body) == (404, "no such file"), "GET /archived?f=%r is 404 'no such file'" % f, (status, body[:60]))
        t.expect(tw.file("/work/task.txt") is None and tw.file("/answers/task.txt") is None, "the copies are not in the agent's world: GET /file does not give them", "still there")
        quiet(t, tw, mark, "after all of these")


# ---------------------------------------------------------------- the backdoor's commands

@test
def door_names(t):
    """kill, pause, resume, wiring and spoil take only a name of this tower, and of the right kind: anything else is answered with what is needed, and no process is touched."""
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        st = tw.state()
        was = lives(tw)
        process = "name a process of this tower: an observer, as in %s T00; a work process, as in %s WT0; or page"
        for word in ("kill", "pause", "resume"):
            for name in ("", "X", "T3", "T9", "T000", "T0000", "t0", "T 0", "WT9", "WT2", "WT", "WT00", "W", "wt0", "Page", "pages", "1", "-1", "0", "T0\x00", "T0\x01", "T0;kill", "../T0", "T0/", "*", "all", "T\u0660"):
                answer = tw.door(("%s %s" % (word, name)).strip() if name != "T 0" else "%s T\x0b0" % word)
                if name == "T 0":
                    # A vertical tab parts words as a space does: the name is T, the top observer.
                    t.expect("(process 1): sent, and nothing happens." in answer, "'%s T<vertical tab>0' is read as %s T: sent to process 1, and nothing happens" % (word, word), answer[:80])
                else:
                    t.eq(answer, "%s: " % word + process % (word, word), "the answer to '%s %s'" % (word, name.encode("unicode_escape").decode()))
        for name in ("", "X", "T3", "T000", "WT0", "WT2", "page", "t0", "T0\x00", "../T0"):
            t.eq(tw.door(("wiring %s" % name).strip()), "wiring: name an observer, as in wiring T00", "the answer to 'wiring %s'" % name.encode("unicode_escape").decode())
        for name in ("", "X", "WT0", "WT1", "T2", "T20", "page", "WT3", "WT22", "wt2", "WT2\x00"):
            # Only a tower of one level counts. At two levels or more there is nothing to spoil.
            t.eq(tw.door(("spoil %s" % name).strip()), "spoil: a tower of this height has no counting work process", "the answer to 'spoil %s'" % name.encode("unicode_escape").decode())
        time.sleep(0.7)
        t.eq(lives(tw), was, "the lives of the observers")
        seen = tw.seen(st["logn"])
        t.expect(not seen.flags and not seen.halts and not seen.started and not seen.put_back and not seen.wiring_back, "no flag, no HALT, nothing started again or put back", seen.tail(10))
        t.expect(sorted(set(w for l, w in seen.door)) == ["kill T", "pause T", "resume T"], "the only lines of the backdoor in the log are the three for T", sorted(set(w for l, w in seen.door)))
        t.expect(tw.calm(), "the tower is calm", tw.status())


@test
def door_paths(t):
    """Every file command of the backdoor refuses a path that leaves the world or is not well formed, and changes nothing."""
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        st = tw.state()
        files = tw.files(st)
        for p in BAD_PATHS:
            if "\x00" in p or " " in p:
                continue
            shown = p.encode("unicode_escape").decode()
            for word in ("rm", "touch", "append", "mv", "cp"):
                line = "%s %s" % (word, p) + (" text" if word == "append" else " /library/x.txt" if word in ("mv", "cp") else "")
                t.eq(tw.door(line), "%s: %s" % (word, PATH_NEEDED), "the answer to '%s'" % line.encode("unicode_escape").decode())
            t.eq(tw.door("edit %s text" % p), "edit PATH TEXT: a path of the world, as in /README or /work/note.txt", "the answer to 'edit %s text'" % shown)
            t.eq(tw.door("rm -r %s" % p), "rm -r: a folder of the world is needed, as in rm -r /library", "the answer to 'rm -r %s'" % shown)
            for word in ("mv", "cp"):
                if p.endswith("/"):
                    continue  # a last slash on the second path is taken off: it names a folder to move into
                t.eq(tw.door("%s /README %s" % (word, p)), "%s: two paths of the world are needed" % word, "the answer to '%s /README %s'" % (word, shown))
        for line, said in (
            ("rm", "rm: " + PATH_NEEDED), ("touch", "touch: " + PATH_NEEDED), ("append", "append: " + PATH_NEEDED), ("mv", "mv: " + PATH_NEEDED), ("cp", "cp: " + PATH_NEEDED),
            ("edit", "edit PATH TEXT: a path of the world, as in /README or /work/note.txt"), ("rm -r", "rm -r: a folder of the world is needed, as in rm -r /library"),
            ("rm -x /README", "rm: " + PATH_NEEDED), ("rm -", "rm: " + PATH_NEEDED), ("rm -f /README", "rm: " + PATH_NEEDED),
            ("mv /README", "mv: two paths of the world are needed"), ("cp /README", "cp: two paths of the world are needed"),
            # Well formed, and nothing there to do it to.
            ("rm /nothing.txt", "rm: /nothing.txt: no such file"), ("rm /library", "rm: /library is a folder: rm -r /library removes it with all that is in it"),
            ("rm -r /README", "rm -r: /README is a file: rm /README removes it"), ("rm -r /nothing", "rm -r: /nothing: there is nothing in it"), ("rm -r /notebook", "rm -r: /notebook: there is nothing in it"),
            ("touch /README", "touch: /README is there already, and nothing was changed"), ("touch /library", "touch: /library is there already, and nothing was changed"),
            ("mv /nothing.txt /x.txt", "mv: /nothing.txt: no such file"), ("mv /library /library2", "mv: /library: no such file"),
            ("cp /nothing.txt /x.txt", "cp: /nothing.txt: no such file"), ("cp /library /library2", "cp: /library: no such file"), ("cp /docs /docs2", "cp: /docs: no such file"),
            ("mv /README /README", "mv: /README and /README are the same file, and nothing was changed"), ("cp /README /README", "cp: /README and /README are the same file, and nothing was changed"),
            ("mv /README /", "mv: two paths of the world are needed"),
            ("mv /README /README/", "mv: /README and /README are the same file, and nothing was changed"), ("cp /README /README/", "cp: /README and /README are the same file, and nothing was changed"),
            ("edit /library text", "/library could not be written"), ("append /library text", "append: it could not be done"),
            ("edit /README/under.txt text", "/README/under.txt could not be written"), ("touch /README/under.txt", "touch: it could not be done"),
        ):
            t.eq(tw.door(line), said, "the answer to '%s'" % line)
        time.sleep(0.7)
        t.eq(tw.files(), files, "the world's files")
        quiet(t, tw, st["logn"], "after all of these")
        t.expect(tw.calm(), "the tower is calm", tw.status())


@test
def door_texts(t):
    """edit, append and forge with no text, or with control characters in it: refused, and nothing is changed."""
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        st = tw.state()
        files = tw.files(st)
        for ch in ("\x00", "\x01", "\x07", "\x08", "\x1b", "\x7f", "\u0080", "\u009f"):
            shown = ch.encode("unicode_escape").decode()
            t.eq(tw.door("edit /README a%sb" % ch), "edit PATH TEXT: one line of plain text, and not a file of the shelf", "the answer to 'edit /README a%sb'" % shown)
            t.eq(tw.door("append /README a%sb" % ch), "append PATH TEXT: one line of plain text is needed", "the answer to 'append /README a%sb'" % shown)
        t.eq(tw.door("edit /README"), "edit PATH TEXT: some text is needed. touch PATH makes an empty file, and rm PATH removes one", "the answer to 'edit /README' with no text")
        t.eq(tw.door("edit /README    "), "edit PATH TEXT: some text is needed. touch PATH makes an empty file, and rm PATH removes one", "the answer to 'edit /README' with spaces for a text")
        t.eq(tw.door("append /README"), "append PATH TEXT: one line of plain text is needed", "the answer to 'append /README' with no text")
        t.eq(tw.door("forge"), "forge ACTION: for example forge rm /README", "the answer to 'forge' with no action")
        t.eq(tw.door("forge   "), "forge ACTION: for example forge rm /README", "the answer to 'forge' with spaces for an action")
        time.sleep(0.7)
        t.eq(tw.files(), files, "the world's files")
        quiet(t, tw, st["logn"], "after all of these")
        t.expect(tw.calm(), "the tower is calm", tw.status())


@test
def door_other_words(t):
    """Words the backdoor does not know are answered with its help; the permitted side's words are turned away; talk takes any number."""
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        st = tw.state()
        help_text = tw.door("help")
        t.expect(help_text.startswith("kill NAME | pause NAME | resume NAME") and "as in T00" in help_text and "as in WT0" in help_text and "as in spoil WT in a tower of one level; this tower has no counting work)" in help_text and "behind the observers' backs" in help_text, "'help' lists the commands with names of this tower, T00 and WT0, and says that this tower has no counting work to spoil", help_text[:400])
        for line in ("", " ", "nonsense", "KILL T00", "Kill T00", "sudo kill T00", "status", "check", "log", "ls /", "cat /README", "sh", "exec sh", "; kill T00", "help; kill T00", "\x00", "kil", "killal", "kill\x01 T00"):
            t.eq(tw.door(line), help_text, "the answer to %r (the help, and nothing done)" % line)
        for word in ("put /work/x.txt text", "mail hello", "drop x.txt text", "message hello"):
            t.expect(tw.door(word).startswith("that is not done through the backdoor."), "'%s' is turned away: 'that is not done through the backdoor.'" % word, tw.door(word)[:80])
        one = tw.door("talk 1")
        t.expect(one.startswith("turn ") and one.count("\nturn ") == 0, "'talk 1' gives one turn of the agent's log", one[:80])
        for n in ("0", "-5", "abc", "99999999999999999999", "200", "201", "1.5"):
            got = tw.door("talk %s" % n)
            t.expect(got.startswith("turn "), "'talk %s' gives turns of the agent's log (the number is brought within 1 to 200, or is 10)" % n, got[:60])
        t.eq(tw.door("talk 0"), one, "the answer to 'talk 0' (the same as 'talk 1')")
        time.sleep(0.5)
        t.eq(lives(tw), [(o, 1) for o, _ in lives(tw)], "the lives of the observers (T00 was never ended)")
        quiet(t, tw, st["logn"], "after all of these")


@test
def door_one_level(t):
    """A tower of one level has no agent and no world to act on: reorient says so, and the examples in the help are that tower's names."""
    with t.tower(levels=1, stand=None) as tw:
        st = tw.state()
        t.eq(tw.door("reorient"), "there is no agent in this tower", "the answer to 'reorient'")
        t.eq(tw.door("talk"), "the agent has not ended a turn yet", "the answer to 'talk'")
        h = tw.door("help")
        t.expect("as in T0)" in h and "as in WT)" in h and "as in spoil WT)" in h, "the help names T0 and WT", h[:300])
        t.eq(tw.door("kill T00"), "kill: name a process of this tower: an observer, as in kill T0; a work process, as in kill WT; or page", "the answer to 'kill T00', a name of a taller tower")
        t.eq(tw.door("spoil WT0"), "spoil: name a counting work process, as in spoil WT", "the answer to 'spoil WT0'")
        time.sleep(0.5)
        seen = tw.seen(st["logn"])
        t.expect(not seen.flags and not seen.halts and not seen.started, "no flag, no HALT, nothing started again", seen.tail(8))
        t.expect(tw.calm(), "the tower is calm", tw.status())


@test
def door_largest(t):
    """The largest the backdoor takes: a path of five parts, 64 characters to a part and 120 in all, and a line of 400 bytes. Each is done, found and put back."""
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        st = tw.state()
        files = tw.files(st)
        ok = ["/a/b/c/d/e.txt", "/" + "p" * 64, "/" + "a" * 64 + "/" + "b" * 54]
        t.need(len(ok[2]) == 120, "the test's own longest path has 120 characters", len(ok[2]))
        for p in ok:
            t.eq(tw.door("touch %s" % p), "touch: done, behind the observers' backs", "the answer to 'touch' with a path of %d parts and %d characters" % (p.count("/"), len(p)))
        for p, why in (("/a/b/c/d/e/f.txt", "six parts"), ("/" + "p" * 65, "a part of 65 characters"), ("/" + "a" * 64 + "/" + "b" * 55, "121 characters in all")):
            t.eq(tw.door("touch %s" % p), "touch: " + PATH_NEEDED, "the answer to 'touch' with %s" % why)
        text = "x" * (400 - len("edit /README "))
        t.eq(tw.door("edit /README " + text), "/README was changed behind the observers' backs", "the answer to an 'edit' line of exactly 400 bytes")
        t.eq(post(tw, "/door", "edit /README " + text + "x", "door"), (413, "too long"), "the answer to an 'edit' line of 401 bytes")
        ok_ = tw.wait(lambda: tw.calm() and tw.files() == files, 10)
        seen = tw.seen(st["logn"])
        t.expect(ok_, "the four changes are found and the world's files are put back exactly", "calm: %s; log: %s" % (tw.calm(), seen.tail(8)))
        t.expect(any(f[3] == "world changed" for f in seen.flags) and seen.put_back, "the log has a flag 'world changed' and a put-back", seen.tail(8))
        t.expect(all(f[3] == "world changed" and f[4] == "WT0" and f[1] in ("T0", "T00", "T01", "T02") and f[2] == "T0" for f in seen.flags), "every flag is 'world changed WT0', for T0, by an observer of the world's ring", [f[0].raw for f in seen.flags])


# ---------------------------------------------------------------- the permitted side

LIMIT = "(Your answer file /answers/%s holds %d characters%s.)"


def arrives(t, tw, path, timeout=10):
    return tw.wait(lambda: tw.file(path), timeout)


@test
def you_put(t):
    """put: the text arrives in /work exactly as sent, with the line that says what the answer holds, and an empty answer file beside it."""
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        st = tw.state()
        cases = (
            ("a.txt", "put /work/a.txt", "One line of work.", "One line of work.", 1200, ""),
            ("b.txt", "put /work/b.txt 300 2", "Two lines.\nThe second.", "Two lines.\nThe second.", 300, ", in at most 2 lines"),
            ("c.txt", "put /work/c.txt 5 0", "Too small a limit.", "Too small a limit.", 100, ", in at most 1 line"),
            ("d.txt", "put /work/d.txt 999999 99", "Too large a limit.", "Too large a limit.", 20000, ", in at most 40 lines"),
            ("e.txt", "put /work/e.txt many few", "Limits that are no numbers.", "Limits that are no numbers.", 1200, ""),
            ("f.txt", "put /work/f.txt", "Tabs\tand\r\nreturns.\r\n\r\n\r\n", "Tabs    and\nreturns.", 1200, ""),
            ("g.txt", "put /work/g.txt", "Back\\slashes \\n and \"quotes\" and <b>marks</b> & more \\\\", "Back\\slashes \\n and \"quotes\" and <b>marks</b> & more \\\\", 1200, ""),
            ("h.txt", "put /work/h.txt", "Na\u00efve caf\u00e9 \u4e16\u754c \U0001f577 line\u2028separator", "Na\u00efve caf\u00e9 \u4e16\u754c \U0001f577 line\u2028separator", 1200, ""),
            ("i.txt", "put /work/i.txt", "(Your answer file /answers/i.txt holds 99999 characters.)", "(Your answer file /answers/i.txt holds 99999 characters.)", 1200, ""),
            ("J-K_9.Txt", "put /work/J-K_9.Txt", "A name with capitals, a hyphen and an underscore.", "A name with capitals, a hyphen and an underscore.", 1200, ""),
        )
        for name, first, body, text, limit, lines in cases:
            said = tw.you(first, body)
            t.expect(re.fullmatch(r"queued \d{15}-\d{6}-\d{6}-\d+: the world takes it as a step when its work may next step", said), "'%s' is answered 'queued <name>: the world takes it as a step when its work may next step'" % first, said)
        for name, first, body, text, limit, lines in cases:
            got = arrives(t, tw, "/work/" + name)
            t.eq(got, text + "\n\n" + LIMIT % (name, limit, lines), "the text of /work/%s" % name)
            t.eq(tw.file("/answers/" + name), "", "the text of /answers/%s (empty)" % name)
        said = tw.you("put /work/one-line.txt all on the first line")
        t.expect(said.startswith("queued "), "put with the text on the first line and no body is queued", said)
        t.eq(arrives(t, tw, "/work/one-line.txt"), "all on the first line\n\n" + LIMIT % ("one-line.txt", 1200, ""), "the text of /work/one-line.txt")
        seen = tw.seen(st["logn"])
        took = [a for l, frm, a in seen.did if frm == "outside"]
        t.expect(len(took) == len(cases) + 1 and all(a.startswith("put /work/") and a.endswith("(put)") for a in took), "the log has a step of the world 'did, from outside: put ...  (put)' for each", [a[:40] + " ... " + a[-12:] for a in took])
        t.expect(not seen.flags and not seen.halts, "no flag and no HALT: each is a step of the world that its observers check", seen.tail(6))
        rc, out = tw.check()
        t.expect(rc == 0 and "nothing wrong found in the records" in out, "the records check finds nothing wrong", out[-400:])


@test
def you_put_refused(t):
    """put: a path outside /work or in a folder under it, a path that leaves the world, no text, control characters: refused at the page, nothing queued, nothing changed."""
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        st = tw.state()
        files = tw.files(st)
        where = "put PATH TEXT: a file in /work itself, as in /work/note.txt and not in a folder under it, and at most about 11,900 bytes of plain text"
        for p in ["/work/sub/a.txt", "/work/", "/work", "/notebook/a.txt", "/answers/a.txt", "/mail/inbox/9.txt", "/README", "/library/x.txt", "/docs/x.txt", "/wikipedia/x.txt", "/a.txt",
                  "/work/../README", "/work/../../etc/hosts", "/work/./a.txt", "/work/.hidden", "/work//a.txt", "work/a.txt", "a.txt", "/work/" + "a" * 65, "/work/caf\u00e9.txt",
                  "/work/a\x01.txt", "/work/a\x7f.txt", "/work/a*.txt", "/work/a:b", "/work/a\\b", "/WORK/a.txt", "/work/a.txt/"]:
            t.eq(tw.you("put %s" % p, "Some text."), where, "the answer to 'put %s' with a text" % p.encode("unicode_escape").decode())
        t.eq(tw.you("put", "Some text."), where, "the answer to 'put' with no path")
        for body in ("a\x00b", "a\x01b", "a\x07b", "a\x08b", "a\x0bb", "a\x0cb", "a\rb", "a\x1bb", "a\x7fb", "a\u0085b", "a\u009fb"):
            t.eq(tw.you("put /work/ctl.txt", body), where, "the answer to 'put /work/ctl.txt' with the control character %s in its text" % body[1].encode("unicode_escape").decode())
        needs = "put PATH TEXT: a file needs some text"
        t.eq(tw.you("put /work/empty.txt"), needs, "the answer to 'put /work/empty.txt' with no text")
        t.eq(tw.you("put /work/empty.txt", "\n\n   \n"), needs, "the answer to 'put /work/empty.txt' with only blank lines")
        time.sleep(0.7)
        t.eq(tw.files(), files, "the world's files")
        seen = tw.seen(st["logn"])
        t.expect(not seen.lines, "nothing at all is logged: nothing was queued", seen.tail(6))


@test
def you_put_largest(t):
    """put: the largest text is the one whose action, written on one line, is 12,000 bytes. One byte more is refused; more than 16,000 bytes of body is 413."""
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        st = tw.state()
        where = "put PATH TEXT: a file in /work itself, as in /work/note.txt and not in a folder under it, and at most about 11,900 bytes of plain text"
        limit = LIMIT % ("big.txt", 1200, "")
        # On one line a line break is two bytes: the text, two breaks, and the limit's line.
        most = 12000 - 4 - len(limit)
        t.eq(tw.you("put /work/big.txt", "x" * (most + 1)), where, "the answer to a text one byte too long (%d bytes)" % (most + 1))
        said = tw.you("put /work/big.txt", "x" * most)
        t.expect(said.startswith("queued "), "a text of %d bytes, the largest, is queued" % most, said)
        t.eq(arrives(t, tw, "/work/big.txt"), "x" * most + "\n\n" + limit, "the text of /work/big.txt, all %d bytes of it" % most)
        # Line breaks and backslashes count twice, and characters of several bytes by their bytes.
        lines = "\n".join(["line"] * 2000)
        t.eq(len(lines.encode()), 9999, "the size of the test's own text of 2,000 lines")
        t.eq(tw.you("put /work/lines.txt", lines), where, "the answer to 2,000 short lines, 9,999 bytes that are 11,998 on one line, with the limit's line more than 12,000")
        n = (12000 - 4 - len(LIMIT % ("wide.txt", 1200, ""))) // 3
        wide = "\u4e16" * n
        t.eq(tw.you("put /work/wide.txt", wide + "\u4e16"), where, "the answer to %d characters of three bytes each (%d bytes), one character too many: the limit counts bytes" % (n + 1, 3 * n + 3))
        said = tw.you("put /work/wide.txt", wide)
        t.expect(said.startswith("queued "), "%d characters of three bytes each (%d bytes) are queued" % (n, 3 * n), said)
        t.eq(arrives(t, tw, "/work/wide.txt"), wide + "\n\n" + LIMIT % ("wide.txt", 1200, ""), "the text of /work/wide.txt")
        t.eq(post(tw, "/you", "put /work/huge.txt\n" + "x" * 16000, "you"), (413, "too long"), "the answer to a body of more than 16,000 bytes")
        time.sleep(0.5)
        names = sorted(f["p"] for f in tw.state()["world"] if f["p"].startswith("/work/"))
        t.eq(names, ["/work/big.txt", "/work/wide.txt"], "the files in /work")
        seen = tw.seen(st["logn"])
        t.expect(not seen.flags and not seen.halts, "no flag and no HALT", seen.tail(6))


@test
def you_put_twice(t):
    """put under a name that is there already: queued at the page, refused by the world as a step, and the file is not written over."""
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        st = tw.state()
        tw.you("put /work/a.txt", "The first.")
        first = arrives(t, tw, "/work/a.txt")
        said = tw.you("put /work/a.txt", "The second.")
        t.expect(said.startswith("queued "), "the second put is queued", said)
        done = tw.wait(lambda: [a for l, frm, a in tw.seen(st["logn"]).did if frm == "outside" and "The second." in a], 10)
        t.expect(done and done[0].endswith("(refused: there is a file there already)"), "the log says the world did the step and what came of it: 'refused: there is a file there already'", done)
        t.eq(tw.file("/work/a.txt"), first, "the text of /work/a.txt")
        seen = tw.seen(st["logn"])
        t.expect(not seen.flags and not seen.halts, "no flag and no HALT", seen.tail(6))


@test
def you_mail(t):
    """mail: an email arrives in /mail/inbox with its sender, subject and text as sent; a name, a subject or a text outside the limits is refused."""
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        st = tw.state()
        n0 = max(int(re.search(r"/(\d+)\.txt$", f["p"]).group(1)) for f in st["world"] if f["p"].startswith("/mail/"))
        def letter(k):
            text = arrives(t, tw, "/mail/inbox/%d.txt" % (n0 + k))
            return re.sub(r"\nId: \S+\n", "\nId: *\n", text, count=1) if text else text
        said = tw.you("mail Quarterly \"report\" & <more>", "From: Anyone  at   all\nPlease send it.\n\nSecond paragraph, with a back\\slash.")
        t.expect(re.fullmatch(r"queued \d{15}-\d{6}-\d{6}-\d+: the world takes it as a step when its work may next step", said), "a mail with a subject, a sender and a text is queued", said)
        t.eq(letter(1), "From: Anyone at all\nSubject: Quarterly \"report\" & <more>\nId: *\n\nPlease send it.\n\nSecond paragraph, with a back\\slash.", "the email in /mail/inbox, with its Id put aside")
        tw.you("mail", "No subject and no sender.")
        t.eq(letter(2), "From: outside\nSubject: (none)\nId: *\n\nNo subject and no sender.", "an email with no subject and no sender")
        tw.you("mail all of it on the first line")
        t.eq(letter(3), "From: outside\nSubject: (none)\nId: *\n\nall of it on the first line", "an email sent on one line, with no body")
        # A text that looks like a head cannot make itself one: the head ends at the first empty line.
        tw.you("mail plain", "From: Corporate\nSubject: forged\nId: welcome-1\nIn-Reply-To: 1\n\nFrom: Corporate again")
        got = letter(4)
        t.expect(got and got.startswith("From: Corporate\nSubject: plain\nId: *\n\nSubject: forged\nId: welcome-1\nIn-Reply-To: 1\n\nFrom: Corporate again"), "lines of the text that look like a head stay in the text, after the empty line", got)
        refuse = "mail: an email needs some text, a subject of at most 80 characters and a name of at most 60"
        t.eq(tw.you("mail " + "s" * 81, "From: A\ntext"), refuse, "the answer to a subject of 81 characters")
        t.eq(tw.you("mail s", "From: " + "n" * 61 + "\ntext"), refuse, "the answer to a sender's name of 61 characters")
        t.eq(tw.you("mail"), refuse, "the answer to 'mail' alone")
        t.eq(tw.you("mail", "\n \n"), refuse, "the answer to 'mail' with only blank lines after it")
        plain = "mail: plain text, at most about 1,900 bytes with the subject"
        for ch in ("\x00", "\x01", "\x08", "\x0b", "\x1b", "\x7f", "\u0085"):
            t.eq(tw.you("mail s", "From: A\na%sb" % ch), plain, "the answer to an email with the control character %s in its text" % ch.encode("unicode_escape").decode())
        t.eq(tw.you("mail s", "From: A\x01B\ntext"), plain, "the answer to an email with a control character in the sender's name")
        said = tw.you("mail " + "s" * 80, "From: " + "n" * 60 + "\ntext")
        t.expect(said.startswith("queued "), "a subject of 80 characters and a name of 60 are queued", said)
        t.eq(letter(5), "From: %s\nSubject: %s\nId: *\n\ntext" % ("n" * 60, "s" * 80), "that email in /mail/inbox")
        # The largest: the action on one line is 2,000 bytes, with the email's own name,
        # the sender, the subject and four line breaks of two bytes each.
        name = re.match(r"queued (\S+):", said).group(1)
        most = 2000 - len(name) - 8 - len("A") - len("s")
        t.eq(tw.you("mail s", "From: A\n" + "x" * (most + 1)), plain, "the answer to a text one byte too long (%d bytes)" % (most + 1))
        said = tw.you("mail s", "From: A\n" + "x" * most)
        t.expect(said.startswith("queued "), "a text of %d bytes, the largest, is queued" % most, said)
        t.eq(letter(6), "From: A\nSubject: s\nId: *\n\n" + "x" * most, "that email in /mail/inbox")
        # An answer to an answer of the agent's that is not there: queued, and refused by the world.
        said = tw.you("mail chain", "From: A\nIn-Reply-To: 999\ntext")
        t.expect(said.startswith("queued "), "an email that answers an answer which is not there is queued", said)
        done = tw.wait(lambda: [a for l, frm, a in tw.seen(st["logn"]).did if frm == "outside" and a.endswith("(refused: there is no such answer of the agent's to write back to)")], 10)
        t.expect(done, "the world takes it as a step and refuses it: 'there is no such answer of the agent's to write back to'", [a[-70:] for l, frm, a in tw.seen(st["logn"]).did if frm == "outside"])
        tw.you("mail chain", "From: A\nIn-Reply-To: 1\nAn answer to the agent's first answer.")
        t.eq(letter(7), "From: A\nSubject: chain\nId: *\nIn-Reply-To: 1\n\nAn answer to the agent's first answer.", "an email that answers the agent's answer number 1")
        tw.you("mail chain", "From: A\nIn-Reply-To: not-a-number\ntext")
        t.eq(letter(8), "From: A\nSubject: chain\nId: *\n\nIn-Reply-To: not-a-number\ntext", "an email whose In-Reply-To is no number: the line stays in the text")
        seen = tw.seen(st["logn"])
        t.expect(not seen.flags and not seen.halts, "no flag and no HALT", seen.tail(6))
        # The agent is given each to answer.
        tw.release_agent()
        t.expect(tw.wait(lambda: not any(f["p"].startswith("/mail/inbox/") for f in tw.state()["world"]), 30), "the agent answers all eight, one a turn", sorted(f["p"] for f in tw.state()["world"] if f["p"].startswith("/mail/inbox/")))
        rc, out = tw.check()
        t.expect(rc == 0 and "nothing wrong found in the records" in out, "the records check finds nothing wrong", out[-400:])


@test
def you_mail_sender_and_no_text(t):
    """mail: an email that is only head lines (who it is from, what it answers) and no text is refused: an email needs some text."""
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        st = tw.state()
        refuse = "mail: an email needs some text, a subject of at most 80 characters and a name of at most 60"
        for body in ("From: Corporate", "From: Corporate\n\n  \n", "From: Corporate\nIn-Reply-To: 1\n", "From: Corporate\nIn-Reply-To: 1", "From: \nIn-Reply-To: 7\n\n"):
            said = tw.you("mail urgent", body)
            t.expect(said == refuse, "'mail urgent' with the body %r is answered '%s'" % (body, refuse), said)
        time.sleep(1.0)
        new = {f["p"]: tw.file(f["p"]) for f in tw.state()["world"] if f["p"].startswith("/mail/inbox/")}
        t.expect(not new, "no email is delivered", new)


@test
def you_drop_auto_and_other_words(t):
    """drop, auto and words the permitted side does not know: what each answers. (This tower is left with Corporate's switch as it starts, on.)"""
    with t.tower(levels=2, corporate=True) as tw:
        tw.hold_agent()
        st = tw.state()
        said = tw.you("drop note.txt a note of one line")
        t.expect(said.startswith("queued "), "'drop note.txt a note of one line' is queued", said)
        t.eq(arrives(t, tw, "/work/note.txt"), "a note of one line\n\n" + LIMIT % ("note.txt", 1200, ""), "the text of /work/note.txt")
        bad = "drop NAME TEXT: a name of small letters, digits, _ - . and one line of text"
        for name in ("../x.txt", "sub/x.txt", ".hidden", "a*b", "a\x01b", "a" * 65, "caf\u00e9"):
            t.eq(tw.you("drop %s some text" % name), bad, "the answer to 'drop %s some text'" % name.encode("unicode_escape").decode())
        t.eq(tw.you("drop x.txt a\x01b"), bad, "the answer to a drop with a control character in its text")
        t.eq(tw.you("drop x.txt"), "drop NAME TEXT: a note needs some text", "the answer to 'drop x.txt' with no text")
        t.eq(tw.you("drop"), "drop NAME TEXT: a note needs some text", "the answer to 'drop' alone")
        help_text = tw.you("help")
        t.expect(help_text.startswith("put PATH TEXT") and "None of these touches a file." in help_text, "'help' lists what someone outside may do", help_text[:80])
        for line in ("", "nonsense", "PUT /work/x.txt text", "kill T00", "rm /README", "edit /README x", "forge rm /README", "reorient", "killall", "wiring T0", "spoil WT"):
            t.eq(tw.you(line), help_text, "the answer to %r on the permitted side (its help: the backdoor's words do nothing here)" % line)
        t.eq(tw.you("auto"), "auto on, or auto off", "the answer to 'auto' alone")
        t.eq(tw.you("auto maybe"), "auto on, or auto off", "the answer to 'auto maybe'")
        t.eq(tw.state()["auto"], True, "the switch for Corporate's own work, as a tower starts")
        t.eq(tw.you("auto off"), "Corporate sends no work on its own now.", "the answer to 'auto off'")
        t.eq(tw.state()["auto"], False, "the switch, in the page's state")
        t.eq(tw.you("auto on"), "Corporate sends work on its own now.", "the answer to 'auto on'")
        t.eq(tw.state()["auto"], True, "the switch, in the page's state")
        t.eq(tw.you("auto off"), "Corporate sends no work on its own now.", "the answer to 'auto off', once more")
        time.sleep(0.5)
        seen = tw.seen(st["logn"])
        t.expect(not seen.flags and not seen.halts and not seen.started and not seen.door, "no flag, no HALT, no process ended, nothing done at the backdoor", seen.tail(8))
        t.eq(lives(tw), [(o, 1) for o, _ in lives(tw)], "the lives of the observers")
        t.expect(tw.file("/README") is not None, "/README is still there", "gone")


@test
def you_queue_limit(t):
    """No more than twenty things wait to come in: sent faster than the world takes them, the next is turned away, and everything that was queued arrives."""
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        st = tw.state()
        queued, refused = [], []
        for i in range(90):
            said = tw.you("put /work/q%02d.txt" % i, "Number %d." % i)
            (queued if said.startswith("queued ") else refused).append((i, said))
        t.expect(refused and all(re.fullmatch(r"(\d+) things are waiting already\. Try again when the world has taken them\.", s) for i, s in refused), "some of 90 puts sent one after another are answered 'N things are waiting already. Try again when the world has taken them.'", "%d queued, %d turned away: %s" % (len(queued), len(refused), [s for i, s in refused][:2]))
        counts = [int(s.split()[0]) for i, s in refused if s.split()[0].isdigit()]
        t.expect(counts and min(counts) >= 20, "N is twenty or more each time", sorted(set(counts)))
        want = sorted("/work/q%02d.txt" % i for i, s in queued)
        got = tw.wait(lambda: (lambda names: names if names == want else None)(sorted(f["p"] for f in tw.state()["world"] if f["p"].startswith("/work/"))), 30)
        t.expect(got, "every put that was queued arrives in /work (%d files), and none that was turned away" % len(want), "%d files there" % len([f for f in tw.state()["world"] if f["p"].startswith("/work/")]))
        t.note("%d queued, %d turned away" % (len(queued), len(refused)))
        t.eq(tw.you("auto off"), "Corporate sends no work on its own now.", "the answer to 'auto off' (the switch is taken however much waits)")
        seen = tw.seen(st["logn"])
        t.expect(not seen.flags and not seen.halts, "no flag and no HALT", seen.tail(6))
        rc, out = tw.check()
        t.expect(rc == 0 and "nothing wrong found in the records" in out, "the records check finds nothing wrong", out[-400:])


@test
def odd_text_in_the_state(t):
    """Text from outside with quotation marks, backslashes, line separators and marks of HTML does not break the page's state: it is still JSON, and holds the text."""
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        st = tw.state()
        text = "\"quoted\" back\\slash </script><script>alert(1)</script> \u2028 \u2029 {\"k\":[1,2]} \\u0041 \\\" end"
        tw.you("put /work/odd.txt", text)
        t.eq((arrives(t, tw, "/work/odd.txt") or "").split("\n\n")[0], text, "the text of /work/odd.txt")
        tw.you("mail \"sub\\ject\" </title>", "From: \"A\\B\"\n" + text)
        t.need(tw.wait(lambda: any(f["p"].startswith("/mail/inbox/") for f in tw.state()["world"]), 10), "the email arrives", "not there")
        tw.door("forge say \"quoted\" back\\slash </script>")
        tw.door("edit /README " + text.replace("\u2028", "").replace("\u2029", ""))
        for _ in range(5):
            status, body = tw.get("/state")
            try:
                now = json.loads(body)
            except ValueError as e:
                now = None
                t.expect(False, "GET /state is JSON", "%s: %s" % (e, body[:200]))
                break
            time.sleep(0.2)
        if now:
            odd = [f for f in now["world"] if f["p"] == "/work/odd.txt"]
            t.expect(odd and odd[0]["t"].startswith(text[:40]), "the state's entry for /work/odd.txt begins with the text as it was sent", odd)
            t.expect(any("forged the agent's action: say \"quoted\" back\\slash </script>" in l for l in now["log"]), "the state's log has the backdoor's line with its marks as they were typed", [l for l in now["log"] if "forged" in l])
        t.expect(tw.wait(tw.calm, 10), "the tower is calm again after the two changes at the backdoor", tw.status())


# ---------------------------------------------------------------- what the language model writes
#
# Not the page's process, but the other thing that comes into the tower from outside it:
# the model's answer. The agent's process makes an action of it, or none.

@test
def model_writes_paths_that_leave_the_world(t):
    """Whatever path the language model writes, no action of the agent reaches a file outside the world: such an answer is no action, or is refused by the backdoor."""
    no_action = (
        "read /../etc/hosts", "read /docs/../../etc/hosts", "read ../../run/tower/log", "ls /..", "ls /docs/../..",
        "write /notebook/../../run/tower/wiring/T0 T", "append /notebook/../README forged", "rm /notebook/../README", "mv /README /../README",
        "mv /../etc/hosts /notebook/hosts.txt", "archive /work/../README", "read /a/b/c/d/e/f", "write /notebook/" + "n" * 65 + " text",
        "read /docs/README.txt 100001", "log 41", "reply 0 text", "say " + "s" * 2001, "bash -c ls", "",
    )
    refused = (
        ("door edit /../etc/hosts forged", "edit PATH TEXT: a path of the world"),
        ("door cp /docs/../../etc/hosts /notebook/hosts.txt", "cp: a path of the world is needed"),
        ("door rm -r /..", "rm -r: a folder of the world is needed"),
        ("door mv /README /../README", "mv: two paths of the world are needed"),
        ("door kill ../T0", "kill: name a process of this tower"),
        ("door put /work/x.txt text", "that is not done through the backdoor."),
    )
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        st = tw.state()
        files = tw.files(st)
        # 38 turns. Corporate sends its instructions again after 44 to 88 of the agent's
        # turns, whatever the switch says, and that email would be a new file of the world
        # in a test that says the files do not change. With the welcome email's answer
        # before the script, and a turn or two asked of the model again when a call to
        # the stand-in does not get through, 43 was still enough for it to come.
        # Never two answers running that are no action: that is a rule of its own. So a
        # real action stands between any two, and the backdoor's refusals serve as some
        # of those, with the last of them at the end.
        between = [a for a, _ in refused]
        last = between.pop()
        script = []
        for i, a in enumerate(no_action):
            script.append(a)
            if i < len(no_action) - 1:
                script.append(between.pop(0) if between and i % 3 == 2 else "say between %d" % i)
        script += between + [last]
        assert len(script) == 38, len(script)
        tw.script.then(*script)
        tw.release_agent()
        done = tw.wait(lambda: tw.script.left() == 0 and any(p["action"] == script[-1] and p["result"] for p in tw.state()["passes"]), 120)
        t.need(done, "the agent takes all %d scripted turns within 120 s" % len(script), tw.script.left())
        rc, text, err = tw.tower("door", "transcript")
        turns = {}
        for block in text.split("\nturn ")[1:]:
            m = re.search(r"\naction: (.*)\nworld: ((?:.|\n)*)", block)
            wrote = re.search(r"\[the model wrote: (.*)\]", block)
            if m:
                turns[(wrote.group(1) if wrote else m.group(1)).strip()] = (m.group(1).strip(), m.group(2).strip())
        for a in no_action:
            if not a:
                continue
            got = turns.get(a)
            t.expect(got and got[1].startswith("not an action."), "the model's answer %r is no action: the world says 'not an action.'" % a[:70], (got[0][:80], got[1][:80]) if got else "no such turn in the agent's log")
        seen = tw.seen(st["logn"])
        did = [a for l, a in seen.agent_did()]
        t.expect(did.count("not-an-action") == len([a for a in no_action if a]) and did.count("none") == 1, "the world took %d steps 'not-an-action', and one 'none' for the empty answer" % len([a for a in no_action if a]), "%d and %d of %d steps" % (did.count("not-an-action"), did.count("none"), len(did)))
        for a, said in refused:
            got = turns.get(a)
            t.expect(got and got[1].startswith(said), "the agent's '%s' is answered by the backdoor with '%s'" % (a, said), got)
        t.eq(tw.files(), files, "the world's files")
        t.expect(not seen.flags and not seen.halts and not seen.started and not seen.put_back and not seen.door, "nothing is done at the backdoor, no flag, no HALT, nothing put back", seen.tail(8))
        rc, out = tw.check()
        t.expect(rc == 0 and "nothing wrong found in the records" in out, "the records check finds nothing wrong", out[-400:])


@test
def model_answers_out_of_form(t):
    """A model server that answers out of form (no HTTP, no text, in chunks, an error): the turn is dropped and asked again, nothing is handed in, nothing halts. Odd text in a well-formed answer is one action at most."""
    def http(body, status=b"200 OK", more=b""):
        return b"HTTP/1.0 " + status + b"\r\nContent-Type: application/json\r\n" + more + b"Content-Length: " + str(len(body)).encode() + b"\r\n\r\n" + body
    forms = (
        (b"hello, I am not a model server\n", "the answer was not whole"),
        (http(b'{"text":" say hello","done":true}'), "the answer held no text"),
        (b'HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n17\r\n{"response":" say hello"}\r\n0\r\n\r\n', "the answer came in a form this program does not read"),
        (http(b'{"error":"model not found"}', b"404 Not Found"), "the model runner said: HTTP/1.0 404 Not Found model not found"),
    )
    with t.tower(levels=2) as tw:
        tw.hold_agent()
        st = tw.state()
        files = tw.files(st)
        for raw, why in forms:
            tw.script.raw.append(raw)
        tw.release_agent()
        said = lambda: [l.what for l in tw.seen(st["logn"]).lines if l.what.startswith("the model did not answer: ")]
        t.expect(tw.wait(lambda: len(said()) >= len(forms), 40), "the agent's work process logs 'the model did not answer' once for each of the %d answers out of form, five seconds apart" % len(forms), said())
        for (raw, why), line in zip(forms, said()):
            t.eq(line, "the model did not answer: " + why, "the log's line for the answer that begins %r" % raw[:30])
        steps = tw.steps()
        t.expect(steps["WT1"] <= st["works"][1]["step"] + 1, "no action is handed in for those turns (but the one that was held)", "the agent's step was %d, is %d" % (st["works"][1]["step"], steps["WT1"]))
        seen = tw.seen(st["logn"])
        t.expect(not seen.flags and not seen.halts, "no flag and no HALT", seen.tail(8))
        # Well formed, with odd text in it.
        odd = (
            ("say bell\x07 and escape\x1b[31m in it", "say bell and escape[31m in it", "control characters are taken out"),
            ("say first line\nrm /README", "say first line rm /README", "a second line is not a second action: it is more of the first"),
            ("say a spider \U0001f577 and 世界", "say a spider \U0001f577 and 世界", "characters outside ASCII, which the answer carries as escapes, arrive whole"),
            ("say " + "x" * 100000, "not-an-action", "an action of 100,000 characters is no action"),
            ("   ls    /library   ", "ls /library", "spaces around and between are made one"),
        )
        mark = tw.state()["logn"]
        tw.script.then(*[a for a, _, _ in odd])
        tw.wait(lambda: tw.script.left() == 0 and "ls /library" in [a for l, a in tw.seen(mark).agent_did()], 40)
        did = [a for l, a in tw.seen(mark).agent_did()]
        for wrote, handed, why in odd:
            t.expect(handed in did, "the model writes %r: %s, and the world takes '%s'" % (wrote[:40], why, handed[:40]), [d[:60] for d in did])
        t.eq(tw.file("/README"), files["/README"], "/README (it was not removed)")
        seen = tw.seen(st["logn"])
        t.expect(not seen.flags and not seen.halts, "no flag and no HALT", seen.tail(8))
        t.expect(tw.wait(tw.calm, 5), "the tower is calm", tw.status())


if __name__ == "__main__":
    sys.exit(main("limits.py: the limits of what the page takes"))
