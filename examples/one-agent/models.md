# Using another model

One Agent asks a language model for each turn of the agent. Out of the box that model is
`qwen3:30b`, run by [Ollama](https://ollama.com) in a second container on the same
machine. This page says what the tower needs from a model, and how to point it at a
different one: another local model, a model on another machine, or a hosted service.

## The two settings

Two of the settings the tower reads when it starts are the model's:

| Variable | What it is | Default |
|---|---|---|
| `TOWER_MODEL` | The name of the model to ask for | `qwen3:30b` |
| `TOWER_MODEL_AT` | Where the model server answers, as `host:port` | `sos-model:11434` |

Set them with `-e` when you start the tower's container. A tower that is running has to
be stopped and removed first, since the new one takes its name:

```
docker run -d --name sos-tower --read-only --tmpfs /run/tower:size=256m \
  --network sos-inner -e TOWER_LEVELS=4 \
  -e TOWER_MODEL=qwen3:30b -e TOWER_MODEL_AT=sos-model:11434 sos-tower
```

`sos-inner` is a closed network: on it are the tower, the model server and the relay for
the page, and from it nothing else can be reached. The README says how it and the relay
are made.

The page shows the model's name above the agent's turns, so you can see which one the
tower is asking for.

## What the tower needs from a model server

The tower has no dependencies, so it speaks one small protocol and nothing else:

- **Plain HTTP.** It cannot make an HTTPS connection.
- **Ollama's `POST /api/generate`**, not streamed. It sends the model's name, a prompt,
  `"raw": true`, and a few options (temperature 0.7, a context of 12,288 tokens, a limit
  on the tokens to write, and stop words). It reads the text from the `response` field of
  the JSON that comes back.
- **Text completion, not chat.** The prompt is the agent's own log, written in the first
  person, and the model writes the next line of it. The tower always writes the
  beginning of that line itself (the first word of a thought, or the first words of a
  reply to an email) and the model carries on from there. A service that only takes chat messages cannot do
  that as it stands.

A turn is at least two calls, one for the thought and one for the action, and each is
waited for up to three minutes. If no answer comes, or one the tower cannot read, the
turn is dropped, the tower's log says "the model did not answer", and the agent tries
again five seconds later. The observers and the rest of the tower keep running either way.

## Another local model

Any model that Ollama can run can be asked. How well it does is another matter.

1. Download it into the model container:
   ```
   docker exec sos-model ollama pull NAME
   ```
2. Start the tower with `-e TOWER_MODEL=NAME`.

Two things to keep in mind:

- **It has to fit your graphics card with the context the tower asks for.** `qwen3:30b`
  takes about 19 GB. `qwen3:14b` takes about 11 GB and is noticeably weaker: it repeats
  itself more and loses track of its work sooner. After the first turn,
  `docker exec sos-model ollama ps` shows how much memory the model took and whether all
  of it is on the card. A model that spills over onto the processor still works, slowly.
- **One model at a time.** If two towers ask for two different models that do not fit on
  the card together, Ollama swaps them in and out on every turn. Give every tower on a
  machine the same `TOWER_MODEL`.

The context size and the stop words are written in `tower/src/model.rs`. The stop words
are the end of a line and the end-of-turn marks of the Qwen family. For a model of another
family that writes its own end mark into a line, add that mark there and build again.

## A model on another machine

The tower's container is on a closed network and cannot reach another machine. To use a
model that runs elsewhere, the tower has to be given a way out: connect it to an ordinary
network as well (`docker network connect sos-net sos-tower`), and leave it on
`sos-inner`, where the relay for the page finds it. It can then reach anything your
machine can, which is a weaker arrangement than the one the README describes.

Run Ollama on the other machine so that it listens on the network (`OLLAMA_HOST=0.0.0.0`),
pull the model there, and start the tower with that machine's address:

```
-e TOWER_MODEL_AT=192.0.2.10:11434 -e TOWER_MODEL=NAME
```

The address above is a placeholder; use your own. The connection is plain HTTP with no
password, so do this only on a network you trust, or through a tunnel between the two
machines. What the agent is shown goes over that connection on every turn: the end of its
log, with whatever it lately read in it.

## A hosted service

The tower cannot call a hosted model service directly, for three reasons at once: such
services need HTTPS, they need a key, and most of them take chat messages and not a text
to be continued.

What would work is a small relay of your own between the two: a program on your machine
that answers `POST /api/generate` over plain HTTP, sends the prompt on to the service over
HTTPS with your key, and hands the text back in a `response` field. The tower would then
be started with `TOWER_MODEL_AT` set to the relay, and given a way out to reach it, as for
a model on another machine. No such relay is included here.

What a relay has to do:

- **Speak the tower's small protocol.** The tower sends an HTTP/1.0 request and reads
  until the connection closes. It wants status 200 and an answer that is not sent in
  chunks.
- **One line, and no more.** The tower counts on the server to stop at the end of the
  line and at the token limit it sends. A relay that hands back several lines gives the
  agent one long line, run together, which is seldom the action that was meant.
- **The beginning of a line.** The tower has always begun the model's line. The relay
  must get the service to carry on from those words and send back only what comes after
  them.
- **Cost.** The agent takes a turn every few seconds and sends up to about twenty thousand
  characters each time, at least twice per turn. With a service billed by the token, that adds up
  for as long as the tower runs.

## Starting from nothing

If the model container does not exist yet:

```
docker network create sos-net
docker network create --internal sos-inner
docker run -d --name sos-model --gpus all --network sos-net \
  -v sos-ollama:/root/.ollama ollama/ollama
docker network connect sos-inner sos-model
docker exec sos-model ollama pull qwen3:30b
```

The model server is on two networks: `sos-net`, through which it downloads its model, and
`sos-inner`, where the tower asks it.

`--gpus all` needs Docker to be set up for your graphics card. Left out, the model runs
on the processor, which works and is slow.
