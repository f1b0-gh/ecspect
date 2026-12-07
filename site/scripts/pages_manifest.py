"""Rebase generated document URLs in a large OKF manifest one document at a time."""
import argparse
import gzip
import json
from pathlib import Path


class JsonReader:
    def __init__(self, stream):
        self.stream = stream
        self.decoder = json.JSONDecoder()
        self.buffer = ""
        self.pos = 0

    def fill(self):
        remaining = self.buffer[self.pos:]
        chunk = self.stream.read(max(65536, len(remaining)))
        self.buffer = remaining + chunk
        self.pos = 0
        return bool(chunk)

    def peek(self):
        while True:
            while self.pos < len(self.buffer) and self.buffer[self.pos].isspace():
                self.pos += 1
            if self.pos < len(self.buffer):
                return self.buffer[self.pos]
            if not self.fill():
                return ""

    def take(self, expected):
        if self.peek() != expected:
            raise ValueError(f"Expected {expected!r} in OKF manifest")
        self.pos += 1

    def value(self):
        self.peek()
        while True:
            try:
                value, self.pos = self.decoder.raw_decode(self.buffer, self.pos)
                return value
            except json.JSONDecodeError:
                if not self.fill():
                    raise


def public_document(doc, base, site, raw, manifest_url):
    def rebase(url):
        if isinstance(url, str) and url.startswith(base) and not url.startswith("//"):
            path = url[len(base):]
            bulk = "okf/manifest.json"
            if path == bulk or path.startswith((bulk + "#", bulk + "?")):
                return manifest_url + path[len(bulk):]
            return raw + path[4:] if path.startswith("okf/") else site + path
        return url
    for key in ("url", "sourceUrl"):
        doc[key] = rebase(doc[key])
    for link in doc["links"]:
        if "url" in link:
            link["url"] = rebase(link["url"])
    return doc


def publish_manifest(source, out, base, site, raw, manifest_url):
    reader = JsonReader(source)
    reader.take("{")
    out.write("{")
    fields = {}
    count = 0
    while reader.peek() != "}":
        if fields:
            reader.take(",")
            out.write(",")
        key = reader.value()
        if key in fields:
            raise ValueError(f"Repeated manifest field {key!r}")
        reader.take(":")
        out.write(json.dumps(key) + ":")
        if key != "documents":
            fields[key] = reader.value()
            json.dump(fields[key], out, ensure_ascii=False)
            continue
        fields[key] = True
        reader.take("[")
        out.write("[")
        while reader.peek() != "]":
            if count:
                reader.take(",")
                out.write(",")
            doc = public_document(reader.value(), base, site, raw, manifest_url)
            out.write(json.dumps(doc, ensure_ascii=False, separators=(",", ":"), allow_nan=False))
            count += 1
        reader.take("]")
        out.write("]")
    reader.take("}")
    if reader.peek() or fields.get("format") != "okf-site-manifest" or fields.get("version") != 1 or count == 0:
        raise ValueError("Invalid or empty OKF site manifest")
    out.write("}\n")
    return count


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path, help="new .json or .json.gz file")
    parser.add_argument("--base", required=True, help="qualified version's deployment prefix")
    parser.add_argument("--site-url", required=True)
    parser.add_argument("--raw-url", required=True)
    parser.add_argument("--manifest-url", required=True)
    args = parser.parse_args()
    if not (args.base.startswith("/") and all(url.endswith("/") for url in (args.base, args.site_url, args.raw_url))):
        parser.error("base, site and raw URLs must identify directories")
    opener = gzip.open if args.output.suffix == ".gz" else open
    with args.original.open(encoding="utf-8") as source, opener(args.output, "xt", encoding="utf-8") as out:
        count = publish_manifest(source, out, args.base, args.site_url, args.raw_url, args.manifest_url)
    print(f"Published URLs for {count} OKF documents")


if __name__ == "__main__":
    main()
