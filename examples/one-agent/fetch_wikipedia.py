"""Fetches the plain text of a list of Wikipedia articles into the folder wikipedia/, one
file an article, in a folder for each topic. Run once: python fetch_wikipedia.py

The text of Wikipedia is under the Creative Commons Attribution-ShareAlike 4.0 licence.
Each file begins with its title and says where it is from. If these files are ever passed
on, that licence goes with them.
"""
import json
import os
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "wikipedia")
API = "https://en.wikipedia.org/w/api.php"
AGENT = "local-reading-script/0.1 (a small offline reading set; python urllib)"

TOPICS = {
    "nature": ["Octopus", "Honey bee", "Jellyfish", "Spider", "Crow", "Oak", "Mushroom", "Coral reef", "Wolf",
               "Tardigrade", "Bird migration", "Volcano", "Glacier", "Rainforest", "Tide"],
    "science": ["Atom", "DNA", "Evolution", "Photosynthesis", "Gravity", "Light", "Entropy", "Plate tectonics",
                "Immune system", "Neuron", "Black hole", "Periodic table", "Water", "Electricity", "Climate"],
    "space": ["Moon", "Sun", "Mars", "Jupiter", "Milky Way", "Comet", "Voyager 1", "International Space Station",
              "Apollo 11", "Exoplanet", "Big Bang", "Solar eclipse", "Saturn", "Asteroid", "Hubble Space Telescope"],
    "mathematics": ["Prime number", "Pi", "0", "Infinity", "Fibonacci sequence", "Pythagorean theorem", "Probability",
                    "Game theory", "Fractal", "Graph theory", "Mathematical proof", "Chaos theory", "Knot theory",
                    "Turing machine", "Cryptography"],
    "technology": ["Computer", "Internet", "Transistor", "Printing press", "Steam engine", "Clock", "Compass",
                   "Bicycle", "Lighthouse", "Telescope", "Radio", "Programming language", "Artificial intelligence",
                   "Fault tolerance", "Watchdog timer"],
    "history": ["Ancient Egypt", "Roman Empire", "Silk Road", "Library of Alexandria", "Renaissance",
                "Industrial Revolution", "Bronze Age", "Vikings", "Maya civilization", "Black Death",
                "Age of Discovery", "Rosetta Stone", "Antikythera mechanism", "Bletchley Park", "Great Wall of China"],
    "people": ["Ada Lovelace", "Alan Turing", "Marie Curie", "Leonardo da Vinci", "Aristotle", "Hypatia",
               "Abraham Wald", "Emmy Noether", "Charles Darwin", "Isaac Newton", "Katherine Johnson", "Grace Hopper",
               "Confucius", "Ibn al-Haytham", "Florence Nightingale"],
    "places": ["Antarctica", "Sahara", "Amazon River", "Mount Everest", "Iceland", "Venice", "Kyoto",
               "Great Barrier Reef", "Mariana Trench", "Galápagos Islands", "Istanbul", "Timbuktu", "Himalayas",
               "Lake Baikal", "Svalbard"],
    "arts": ["Music", "Poetry", "Haiku", "Fable", "Jazz", "Painting", "Origami", "Chess", "Theatre", "Calligraphy",
             "Folklore", "Fairy tale", "Sonnet", "Storytelling", "Go (game)"],
    "everyday": ["Bread", "Tea", "Coffee", "Salt", "Paper", "Glass", "Soap", "Sleep", "Dream", "Memory", "Boredom",
                 "Curiosity", "Play (activity)", "Friendship", "Walking"],
}


def slug(title):
    s = title.lower().replace("á", "a")
    s = re.sub(r"[^a-z0-9]+", "-", s).strip("-")
    return s or "untitled"


def fetch(title):
    q = urllib.parse.urlencode({"action": "query", "prop": "extracts", "explaintext": 1, "redirects": 1,
                                "format": "json", "formatversion": 2, "titles": title})
    req = urllib.request.Request(API + "?" + q, headers={"User-Agent": AGENT})
    for attempt in range(5):
        try:
            with urllib.request.urlopen(req, timeout=60) as r:
                pages = json.load(r).get("query", {}).get("pages", [])
            break
        except urllib.error.HTTPError as e:
            # "Too many requests": wait as long as the site asks, and a little more.
            if e.code != 429 or attempt == 4:
                raise
            time.sleep(int(e.headers.get("Retry-After") or 30) + 2)
    if not pages or pages[0].get("missing") or not pages[0].get("extract"):
        return None, None
    return pages[0]["title"], pages[0]["extract"]


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    total = got = 0
    missing = []
    for topic, titles in TOPICS.items():
        os.makedirs(os.path.join(OUT, topic), exist_ok=True)
        for t in titles:
            path = os.path.join(OUT, topic, slug(t) + ".txt")
            if os.path.exists(path):
                got += 1
                total += os.path.getsize(path)
                continue
            try:
                name, text = fetch(t)
            except Exception as e:  # a failed fetch is reported, and the rest go on
                name, text = None, None
                print("  could not fetch", t, "-", type(e).__name__)
            if text is None:
                missing.append(t)
                continue
            text = re.sub(r"\n{3,}", "\n\n", text).strip()
            body = f"{name}\n(from Wikipedia, the free encyclopedia; text under CC BY-SA 4.0)\n\n{text}\n"
            open(path, "w", encoding="utf-8", newline="\n").write(body)
            got += 1
            total += len(body.encode("utf-8"))
            time.sleep(2.5)  # one article every few seconds: the site limits how fast it may be asked
        print(f"{topic}: done")
    print(f"{got} articles, {total / 1e6:.1f} MB; not found: {missing or 'none'}")


if __name__ == "__main__":
    main()
