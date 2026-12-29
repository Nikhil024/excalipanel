"""Hands over what a security assessment needs to know of an architecture, and nothing else.

    python3 assessment.py make landscape.json > context.json                      from a model that was exported from Excalipanel
    python3 assessment.py make --with-texts landscape.json > context.json         also with captions and descriptions
    python3 assessment.py read context.json                                       checks it as whoever gets it would, and says what's in it

Whoever has the landscape runs `make`, looks at what comes out, and passes that on. Nothing here connects to anything.
docs/architecture/api-assessment.md says what each field means.
"""
import json
import re
import sys

FORMAT = "excalipanel-assessment-context"
VERSION = 1
KINDS = {"actor", "system", "app", "store", "component", "group"}
STATUS = {"live", "future", "deprecated", "removed"}
DIRECTIONS = {"outgoing", "both", "none"}
# all there may be, by where it is. What isn't in here is refused, so that nothing gets along by accident
FIELDS = {
    "": {"format", "version", "about", "domains", "parts", "connections", "outside"},
    "about": {"name", "label", "revision", "exported", "texts"},
    "domains": {"id", "name"},
    "parts": {"id", "name", "type", "domain", "within", "external", "status", "technologies", "tags", "caption", "description"},
    "connections": {"id", "name", "from", "to", "via", "direction", "status", "technologies", "tags", "description"},
    "outside": {"id", "name"},
}
MAIL = re.compile(r"[\w.+-]+@[\w-]+\.[\w.-]+")
PASSWORD = re.compile(r"://[^/\s:@]*:[^/\s@]+@")


class Wrong(Exception):
    pass


def make(exchange, texts=False):
    """The context, from a model that was exported as JSON."""
    if exchange.get("format") != "excalipanel-model" or exchange.get("version") != 1:
        raise Wrong("this isn't an exported model of version 1")
    technologies = {t["id"]: t["name"] for t in exchange.get("technologies", [])}
    tags = {t["id"]: f"{g['name']}: {t['name']}" for g in exchange.get("tagGroups", []) for t in g.get("tags", [])}
    source = exchange.get("source") or {}

    def common(x):
        out = {"id": x["id"], "name": x.get("name", ""), "status": x.get("status", "live")}
        out["technologies"] = [technologies[t] for t in x.get("technologies", []) if t in technologies]
        out["tags"] = [tags[t] for t in x.get("tags", []) if t in tags]
        if texts:
            out.update({k: x[k] for k in ("caption", "description") if x.get(k)})
        return out

    def part(o):
        out = {**common(o), "type": o["type"], "domain": o.get("domain"), "external": o.get("external", False)}
        if o.get("parent"):
            out["within"] = o["parent"]
        return out

    def connection(c):
        out = {**common(c), "from": c["from"], "to": c["to"], "direction": c.get("direction", "outgoing")}
        if c.get("via"):
            out["via"] = c["via"]
        return out

    about = {"name": exchange.get("name", ""), "revision": source.get("revision", 0), "exported": source.get("exported", 0), "texts": texts}
    if source.get("label"):
        about["label"] = source["label"]
    return {
        "format": FORMAT, "version": VERSION, "about": about,
        "domains": [{"id": d["id"], "name": d["name"]} for d in exchange.get("domains", [])],
        "parts": [part(o) for o in exchange.get("objects", [])],
        "connections": [connection(c) for c in exchange.get("connections", [])],
        # what's only named, as it isn't in what was exported
        "outside": [{"id": r["id"], "name": r["name"]} for r in exchange.get("references", []) if r["kind"] == "object"],
    }


def check(c):
    """Whether it's whole, and has nothing in it that it isn't to have."""
    def only(at, x):
        more = set(x) - FIELDS[at]
        if more:
            raise Wrong(f"{at or 'the context'} has {', '.join(sorted(more))}, which isn't a part of it")

    if not isinstance(c, dict) or c.get("format") != FORMAT:
        raise Wrong("this isn't a context")
    if c.get("version") != VERSION:
        raise Wrong(f"this is version {c.get('version')}, and only {VERSION} is known")
    only("", c)
    only("about", c["about"])
    for at in ("domains", "parts", "connections", "outside"):
        for x in c[at]:
            only(at, x)
        ids = [x["id"] for x in c[at]]
        if len(ids) != len(set(ids)):
            raise Wrong(f"an id is there twice in {at}")
    domains, parts = {d["id"] for d in c["domains"]}, {p["id"]: p for p in c["parts"]}
    known = set(parts) | {o["id"] for o in c["outside"]}
    for p in c["parts"]:
        if p["type"] not in KINDS or p["status"] not in STATUS:
            raise Wrong(f"{p['id']} is a {p['type']} that's {p['status']}, which isn't known")
        if p.get("domain") not in domains | {None}:
            raise Wrong(f"the domain of {p['id']} isn't there")
        way, at = set(), p
        while at and at.get("within"):
            if at["id"] in way or at["within"] not in known:
                raise Wrong(f"what {p['id']} is in isn't there, or it's in itself")
            way.add(at["id"])
            at = parts.get(at["within"])
    for x in c["connections"]:
        if x["direction"] not in DIRECTIONS or x["status"] not in STATUS:
            raise Wrong(f"{x['id']} goes {x['direction']} and is {x['status']}, which isn't known")
        for end in ("from", "to", "via"):
            if x.get(end, x["from"]) not in known:
                raise Wrong(f"{end} of {x['id']} isn't there")
    text = json.dumps(c, ensure_ascii=False)
    if MAIL.search(text) or PASSWORD.search(text):
        raise Wrong("there's a mail address or a password in it")
    if not c["about"]["texts"] and any("description" in x or "caption" in x for x in c["parts"] + c["connections"]):
        raise Wrong("there are texts in it, and it says that there are none")


def summary(c):
    """What somebody who assesses it looks at first."""
    parts = {x["id"]: x for x in c["parts"]}
    names = {x["id"]: x["name"] for x in c["parts"] + c["outside"]}
    foreign = {i for i, p in parts.items() if p["external"] or p["type"] == "actor"} | {o["id"] for o in c["outside"]}
    across = [x for x in c["connections"] if (x["from"] in foreign) != (x["to"] in foreign)]
    return {
        "name": c["about"]["name"], "parts": len(parts), "connections": len(c["connections"]),
        "stores": sorted(p["name"] for p in parts.values() if p["type"] == "store"),
        "tagged": {t: sorted(x["name"] for x in c["parts"] + c["connections"] if t in x["tags"]) for t in sorted({t for x in c["parts"] + c["connections"] for t in x["tags"]})},
        "crossing": sorted(f"{names[x['from']]} -> {names[x['to']]}: {x['name']}" for x in across),
    }


def main(args):
    texts = "--with-texts" in args
    args = [a for a in args if a != "--with-texts"]
    if len(args) != 2 or args[0] not in ("make", "read"):
        print(__doc__, file=sys.stderr)
        return 2
    try:
        with open(args[1], encoding="utf-8") as f:
            v = json.load(f)
        if args[0] == "make":
            v = make(v, texts)
        check(v)
        print(json.dumps(v if args[0] == "make" else summary(v), indent=2, ensure_ascii=False))
        return 0
    except (Wrong, KeyError, TypeError, ValueError, OSError) as e:
        print(f"refused: {type(e).__name__ + ': ' if not isinstance(e, Wrong) else ''}{e}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
