"""Report upstream deprecation annotations and their release-scoped replacement references."""
from collections import Counter
import json
from pathlib import Path


MISSING = object()


def pointer(parts):
    return "/" + "/".join(part.replace("~", "~0").replace("/", "~1") for part in parts)


def lookup(schema, parts):
    value = schema
    for part in parts:
        if isinstance(value, dict) and part in value:
            value = value[part]
        elif isinstance(value, list) and part.isdecimal() and int(part) < len(value):
            value = value[int(part)]
        else:
            return MISSING
    return value


def annotations(schema):
    found = {}

    def visit(value, path):
        if isinstance(value, list):
            for i, child in enumerate(value):
                visit(child, (*path, str(i)))
        elif isinstance(value, dict):
            if "@deprecated" in value:
                note = value["@deprecated"]
                if (not isinstance(note, dict) or not all(isinstance(note.get(key), str) and note[key].strip()
                                                          for key in ("since", "message"))):
                    raise ValueError(f"invalid deprecation annotation at {pointer(path)}")
                refs = note.get("superseded_by", [])
                if not isinstance(refs, list) or not all(isinstance(ref, str) and ref for ref in refs):
                    raise ValueError(f"invalid successor list at {pointer(path)}")
                found[path] = note
            for key, child in value.items():
                if key != "@deprecated":
                    visit(child, (*path, key))

    visit(schema, ())
    return found


def node_kind(parts):
    if len(parts) >= 2 and parts[-2] == "enum":
        return "enum"
    if len(parts) >= 2 and parts[-2] == "attributes":
        return "attribute"
    if len(parts) == 2 and parts[0] in {"classes", "objects", "profiles", "categories", "extensions"}:
        return "definition"
    return "other"


def follow_attributes(schema, owner, names):
    for index, name in enumerate(names):
        array = name.endswith("[*]")
        field = name[:-3] if array else name
        target = (*owner, "attributes", field)
        attr = lookup(schema, target)
        if not isinstance(attr, dict) or (array and attr.get("is_array") is not True):
            return None
        if index + 1 == len(names):
            return pointer(target)
        if (attr.get("is_array") is True) != array or not isinstance(attr.get("object_type"), str):
            return None
        owner = ("objects", attr["object_type"])
    return None


def successor_pointer(schema, path, reference):
    kind = node_kind(path)
    if kind == "enum":
        sibling = (*path[:-1], reference)
        if lookup(schema, sibling) is not MISSING:
            return pointer(sibling)
        path, kind = path[:-2], "attribute"

    parts = reference.split(".")
    first = parts[0].removesuffix("[*]")
    if kind == "attribute":
        owner = path[:-2]
        if lookup(schema, (*owner, "attributes", first)) is not MISSING:
            return follow_attributes(schema, owner, parts)
        if lookup(schema, ("dictionary", "attributes", first)) is not MISSING:
            link = follow_attributes(schema, ("dictionary",), parts)
            if link:
                return link
    if kind not in {"definition", "attribute"}:
        return None
    roots = [(namespace, first) for namespace in ("classes", "objects")
             if lookup(schema, (namespace, first)) is not MISSING]
    if len(roots) != 1 or parts[0] != first:
        return None
    return pointer(roots[0]) if len(parts) == 1 else follow_attributes(schema, roots[0], parts[1:])


def successor_links(schema, path, note):
    return [{"reference": ref, "pointer": successor_pointer(schema, path, ref)}
            for ref in (note or {}).get("superseded_by", [])]


def lifecycle(old, new, left, right, path):
    if left is None:
        return "added_occurrence" if lookup(old, path) is MISSING else "newly_deprecated"
    if right is None:
        return "item_removed" if lookup(new, path) is MISSING else "annotation_lifted"
    return "retained" if left == right else "changed"


def deprecation_report(old, new):
    before, after = annotations(old), annotations(new)
    entries = []
    for path in sorted(before.keys() | after.keys()):
        left, right = before.get(path), after.get(path)
        status = lifecycle(old, new, left, right, path)
        kind = node_kind(path)
        row = {"pointer": pointer(path), "kind": kind, "status": status, "before": left, "after": right,
               "before_successors": successor_links(old, path, left), "after_successors": successor_links(new, path, right)}
        if status == "added_occurrence" and kind == "attribute" and path[0] in {"classes", "objects"}:
            previous = ("dictionary", "attributes", path[-1])
            if before.get(previous) == right:
                row["prior_dictionary_pointer"] = pointer(previous)
        entries.append(row)
    counts = dict(sorted(Counter(row["status"] for row in entries).items()))
    return {"format_version": 1, "before_version": old["version"], "after_version": new["version"],
            "summary": {"before": len(before), "after": len(after), "by_status": counts}, "entries": entries}


def write_deprecations(old, new, output):
    report = deprecation_report(old, new)
    Path(output).write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n")
    return report["summary"]
