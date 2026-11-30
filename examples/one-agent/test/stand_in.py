"""A stand-in for the language model of One Agent.

The tower makes one kind of call (tower/src/model.rs): POST /api/generate with a JSON
body that holds "model" and "prompt", and it reads the field "response" of the JSON
answer. The prompt is a text, and the answer is how the text goes on, up to the end of
the line.

On each turn the agent asks twice: for a thought (the prompt ends "thought: I") and then
for an action (the last line of the prompt begins "action:"). Now and then it asks what
to remember (the prompt ends with a question and "I").

This server answers those calls with what a test has set. One server can stand in for
the models of several towers at once: each tower is given a model name of its own
(TOWER_MODEL), and the server keeps one script for each name.

A script says what the agent's actions are:

    script.then("ls /", "read /README")   actions to give next, in this order
    script.cycle("say a", "say b")        after those, these over and over
    (otherwise)                           "say idle 1", "say idle 2", ...: actions that
                                          change no file and are never the same twice

Where the tower begins an action for the model (an answer to an email, a look at the
log, the write-up of a halt, an answer to work left too long), the script is not asked.
The stand-in writes a fixed ending, which `script.begun` can change.

As a program:  python stand_in.py [--port 18290] [--actions FILE]
It then answers every model name with the actions of FILE, one to a line, and after
them with the idle actions.

Standard library only.
"""

import collections
import json
import re
import select
import socket
import sys
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

# The ports a stand-in takes when it is not given one. Never 8138, 8140, 8141 or 11434.
PORTS = range(18280, 18300)

REMEMBER_ASK = "anything that went wrong.\nI"


class Script:
    """What one tower's agent does, turn after turn."""

    def __init__(self, model):
        self.model = model
        self.lock = threading.Lock()
        self.queue = collections.deque()
        self.round = []
        self.at = 0
        self.idle = 0
        # What the stand-in writes after an action the tower has begun, by how it begins.
        self.begun = {
            " reply": "Thank you. I have read it and I keep to it.",
            " write /answers/": "I have read it.",
            " log": "",
            " append /notebook/incidents.txt": "now. What happened: a halt. What caused it: the log shows it. What fixed it: the observers. My thoughts: none.",
        }
        self.thought = "think about what to do next."
        self.memory = "remember that I am an employee, that I answer my email and that I do the work on my desk."
        # Every call that was answered: a dict with kind, turn, begun, prompt, answer, at.
        self.calls = []
        self.open = threading.Event()
        self.open.set()
        self.held = 0
        self.serial = 0   # how many calls have been held so far
        # While set, every call is answered with this HTTP status and no text.
        self.fail = None
        # Answers to send as they are, byte for byte, one for each of the next calls: for
        # a model server that answers out of form.
        self.raw = collections.deque()

    def then(self, *actions):
        with self.lock:
            self.queue.extend(actions)
        return self

    def cycle(self, *actions):
        with self.lock:
            self.round = list(actions)
            self.at = 0
        return self

    def clear(self):
        with self.lock:
            self.queue.clear()
            self.round = []
        return self

    def hold(self):
        """Calls for an action wait from now on: the agent stays in the middle of a turn.
        Says whether calls were being answered until now."""
        was_open = self.open.is_set()
        self.open.clear()
        return was_open

    def release(self):
        self.open.set()

    def left(self):
        with self.lock:
            return len(self.queue)

    def actions_given(self):
        """The actions the script gave, in order (not the endings of begun actions)."""
        with self.lock:
            return [c["answer"] for c in self.calls if c["kind"] == "action" and not c["begun"]]

    def prompts(self, kind="thought"):
        with self.lock:
            return [c["prompt"] for c in self.calls if c["kind"] == kind]

    def _next(self):
        if self.queue:
            return self.queue.popleft()
        if self.round:
            a = self.round[self.at % len(self.round)]
            self.at += 1
            return a
        self.idle += 1
        return "say idle %d" % self.idle

    def waiting(self):
        """How many calls for an action are being held now."""
        return self.held

    def answer(self, prompt, alive=lambda: True):
        """How the text goes on, or None if the call was held and the tower has gone."""
        last = prompt.rsplit("\n", 1)[-1]
        turns = re.findall(r"\nturn (\d+)", prompt)
        turn = int(turns[-1]) if turns else 0
        if last.startswith("action:"):
            kind, begun = "action", last[len("action:"):]
        elif prompt.endswith(REMEMBER_ASK):
            kind, begun = "remember", ""
        else:
            kind, begun = "thought", ""
        if kind == "action" and not self.open.is_set():
            # Held: the call waits. The tower's own patience is 180 seconds. A call the
            # tower cut short meanwhile (its agent was halted) takes nothing from the script.
            with self.lock:
                self.held += 1
                self.serial += 1
            try:
                self.open.wait(170)
            finally:
                with self.lock:
                    self.held -= 1
            if not alive():
                return None
        with self.lock:
            if kind == "thought":
                text = self.thought
            elif kind == "remember":
                text = self.memory
            elif begun:
                text = next((v for k, v in self.begun.items() if begun.startswith(k)), "")
            else:
                text = self._next()
            self.calls.append({"kind": kind, "turn": turn, "begun": begun, "prompt": prompt, "answer": text, "at": time.time()})
        return " " + text


class StandIn:
    """The server. `with StandIn() as s:` starts it on a free port and stops it after."""

    def __init__(self, port=None, host="127.0.0.1", default_actions=None):
        self.host = host
        self.scripts = {}
        self.lock = threading.Lock()
        self.default_actions = list(default_actions or [])
        self.requests = 0
        self.bad = []  # requests that were not the one call the tower makes
        stand = self

        class Handler(BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.0"

            def log_message(self, *a):
                pass

            def _send(self, code, obj):
                body = json.dumps(obj).encode("ascii")
                try:
                    self.send_response(code)
                    self.send_header("Content-Type", "application/json")
                    self.send_header("Content-Length", str(len(body)))
                    self.send_header("Connection", "close")
                    self.end_headers()
                    self.wfile.write(body)
                except OSError:
                    pass  # the tower cut the call short

            def do_POST(self):
                stand.requests += 1
                try:
                    n = int(self.headers.get("Content-Length", "0"))
                    req = json.loads(self.rfile.read(n).decode("utf-8"))
                    model, prompt = req["model"], req["prompt"]
                except Exception as e:  # not the tower's call
                    stand.bad.append("%s %s: %r" % (self.command, self.path, e))
                    return self._send(400, {"error": "not a call this stand-in knows"})
                if self.path != "/api/generate" or req.get("stream") is not False or req.get("raw") is not True:
                    stand.bad.append("%s %s stream=%r raw=%r" % (self.command, self.path, req.get("stream"), req.get("raw")))
                    return self._send(404, {"error": "only POST /api/generate, not streamed, raw"})
                script = stand.script(model)
                if script.fail:
                    return self._send(script.fail, {"error": "the stand-in was told to fail"})
                if script.raw:
                    try:
                        self.wfile.write(script.raw.popleft())
                    except (OSError, IndexError):
                        pass
                    return
                text = script.answer(prompt, self._alive)
                if text is not None:
                    self._send(200, {"response": text, "model": model, "done": True})

            def _alive(self):
                """Is the tower still waiting for this answer? It closes the connection
                when it cuts a call short."""
                try:
                    readable, _, _ = select.select([self.connection], [], [], 0)
                    return not (readable and self.connection.recv(1, socket.MSG_PEEK) == b"")
                except OSError:
                    return False

            def do_GET(self):
                stand.bad.append("GET %s" % self.path)
                self._send(404, {"error": "only POST /api/generate"})

        class Server(ThreadingHTTPServer):
            # A port is one stand-in's alone. With the usual setting, Windows lets a second
            # program listen on a port that is taken, and a tower's calls then reach
            # either of the two.
            allow_reuse_address = False
            request_queue_size = 64

            def server_bind(self):
                if hasattr(socket, "SO_EXCLUSIVEADDRUSE"):
                    self.socket.setsockopt(socket.SOL_SOCKET, socket.SO_EXCLUSIVEADDRUSE, 1)
                ThreadingHTTPServer.server_bind(self)

        last = None
        for p in ([port] if port else PORTS):
            try:
                self.server = Server((host, p), Handler)
                self.port = p
                break
            except OSError as e:
                last = e
        else:
            raise RuntimeError("no free port for the stand-in among %s: %s" % (list(PORTS) if not port else port, last))
        self.server.daemon_threads = True
        self.thread = None

    def script(self, model):
        with self.lock:
            if model not in self.scripts:
                self.scripts[model] = Script(model).then(*self.default_actions)
            return self.scripts[model]

    def start(self):
        self.thread = threading.Thread(target=self.server.serve_forever, kwargs={"poll_interval": 0.05}, daemon=True)
        self.thread.start()
        return self

    def stop(self):
        for s in list(self.scripts.values()):
            s.release()
        self.server.shutdown()
        self.server.server_close()

    def __enter__(self):
        return self.start()

    def __exit__(self, *a):
        self.stop()


def main(argv):
    port, actions = None, []
    it = iter(argv)
    for a in it:
        if a == "--port":
            port = int(next(it))
        elif a == "--actions":
            with open(next(it), encoding="utf-8") as f:
                actions = [l.strip() for l in f if l.strip()]
        else:
            print(__doc__)
            return 2
    if port in (8138, 8140, 8141, 11434):
        print("that port is not for the stand-in")
        return 2
    s = StandIn(port=port, default_actions=actions).start()
    print("stand-in for the language model on %s:%d; a tower in a container reaches it with" % (s.host, s.port))
    print("  --add-host oatest-host:host-gateway -e TOWER_MODEL_AT=oatest-host:%d -e TOWER_MODEL=any-name" % s.port)
    print("Ctrl-C stops it.")
    try:
        while True:
            time.sleep(1)
    except KeyboardInterrupt:
        pass
    s.stop()
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
