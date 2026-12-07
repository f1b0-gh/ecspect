"""Publish a qualified subpath build within the GitHub Pages site size limit."""
import argparse
import hashlib
from html import escape, unescape
import io
import json
import posixpath
from pathlib import Path, PurePosixPath
import re
import shutil
import subprocess
import tarfile
from urllib.parse import quote, urlsplit

LIMIT = 1_000_000_000
STYLE = re.compile(rb"<style>(.*?)</style>", re.DOTALL)


def member_path(name):
    name = name.removeprefix("./")
    path = PurePosixPath(name)
    if path.is_absolute() or ".." in path.parts or not path.name or path.as_posix() != name:
        raise ValueError(f"Unexpected archive path: {name!r}")
    return name


def archive_files(archive):
    seen = set()
    for entry in archive:
        if entry.isdir():
            continue
        name = member_path(entry.name)
        if not entry.isfile() or name in seen:
            raise ValueError(f"Unexpected or repeated archive entry: {name}")
        seen.add(name)
        yield name, entry


def publish_sources(args):
    # A separate bare repo holds generated documents, with no working-tree copies.
    if args.git_dir.exists() or args.manifest.exists():
        raise FileExistsError("Use a new Git directory and manifest path")
    subprocess.run(["git", "init", "--quiet", "--bare", args.git_dir], check=True)
    command = ["git", "-C", args.git_dir, "fast-import", "--quiet", "--done"]
    with subprocess.Popen(command, stdin=subprocess.PIPE) as git:
        prefix = ("commit refs/heads/documents\ncommitter ECSpect <noreply@github.com> "
                  + str(args.epoch) + " +0000\ndata 25\nQualified catalogue files\ndeleteall\n")
        git.stdin.write(prefix.encode())
        with tarfile.open(args.archive, "r|gz") as archive:
            for name, entry in archive_files(archive):
                if not name.startswith("okf/"):
                    continue
                source = archive.extractfile(entry)
                if name == "okf/manifest.json":
                    with args.manifest.open("xb") as manifest:
                        shutil.copyfileobj(source, manifest, 1024 * 1024)
                    continue
                path = name.removeprefix("okf/")
                if not re.fullmatch(r"[a-zA-Z0-9._/%+@=:-]+", path):
                    raise ValueError(f"Unexpected source path {path!r}")
                git.stdin.write(f"M 100644 inline {path}\ndata {entry.size}\n".encode())
                shutil.copyfileobj(source, git.stdin, 1024 * 1024)
                git.stdin.write(b"\n")
        git.stdin.write(b"\ndone\n")
        git.stdin.close()
        if git.wait():
            raise ValueError("Git refused the generated document tree")
    if not args.manifest.is_file():
        raise ValueError("Qualified source manifest missing")
    subprocess.run(["git", "-C", args.git_dir, "rev-parse", "refs/heads/documents"], check=True)


def compact_row_json(match):
    original = match[1]
    # The producer prints one property per line using two spaces per level.
    # Preserve the literal spelling of every JSON token, including numbers and escapes.
    try:
        json.loads(unescape(original.decode()))
    except ValueError:
        return match[0]
    lines = []
    for line in original.split(b"\n"):
        stripped = line.lstrip(b" ")
        if line.startswith(b'  "') or stripped == line == b"}":
            lines.append(b"\n")
        lines.append(stripped)
    return (b'<pre tabindex="0" style="white-space:pre-wrap;overflow-wrap:anywhere"><code>'
            + b"".join(lines) + b"</code></pre>")


def html_page(data, base, raw_url, manifest_url, styles, home, route=None):
    def stylesheet(match):
        css = match[1]
        name = "_astro/" + hashlib.sha256(css).hexdigest()[:16] + ".css"
        styles[name] = css
        return f'<link rel="stylesheet" href="{base}{name}">'.encode()
    data = STYLE.sub(stylesheet, data)
    source = re.compile(rb'((?:href|src)=")' + re.escape((base + "okf/").encode()) + rb'([^"]+)"')
    def rewrite(match):
        name = match[2].decode()
        url = manifest_url if name == "manifest.json" else raw_url + name
        return match[1] + url.encode() + b'"'
    anchor = re.compile(rb"<a\b[^<>]*>")
    data = anchor.sub(lambda tag: source.sub(rewrite, tag[0]), data)
    if home:
        brand = re.search(rb'<a class="brand" href="([^"]+)"', data)
        if not brand or brand[1] != base.encode():
            raise ValueError(f"Qualified home does not use base {base}")
        link = f'<a href="{base}downloads/">CSV downloads</a></nav>'.encode()
        if b"</nav>" not in data:
            raise ValueError("Catalogue home navigation missing")
        data = data.replace(b"</nav>", link, 1)
    if route and route.startswith("correspondences/") and ("/rows/" in route or "/targets/" in route):
        # Relative HTML links save the repeated release fingerprint on mapping detail pages.
        directory = posixpath.dirname(route)
        def local_link(match):
            old = match[2].decode()
            parts = urlsplit(old)
            if not parts.path.startswith(base) or parts.netloc:
                return match[0]
            relative = posixpath.relpath(parts.path[len(base):] or ".", directory)
            if parts.path.endswith("/"):
                relative += "/"
            if parts.query:
                relative += "?" + parts.query
            if parts.fragment:
                relative += "#" + parts.fragment
            if len(relative) >= len(old) or ":" in relative.split("/")[0]:
                return match[0]
            return match[1] + relative.encode() + b'"'
        href = re.compile(rb'(href=")(/[^"]*)"')
        data = anchor.sub(lambda tag: href.sub(local_link, tag[0]), data)
        if "/rows/" in route:
            code = re.compile(rb'<pre tabindex="0" style="overflow-x:auto"><code>(\{\n  ".*?)</code></pre>', re.DOTALL)
            data = code.sub(compact_row_json, data)
    return data


def downloads_page(manifest, release, manifest_url):
    rows = []
    for row in sorted(manifest["exports"], key=lambda r: (r["version"], r["name"])):
        name = row["name"]
        if not re.fullmatch(r"[a-z0-9.-]+\.csv", name):
            raise ValueError(f"Unexpected CSV filename {name}")
        item = name.removeprefix(row["version"] + "-").removesuffix(".csv")
        url = escape(release + name, quote=True)
        rows.append(f'<tr><td>{escape(row["version"])}</td><th scope="row">{escape(item)}</th>'
                    f'<td>{row["rows"]:,}</td><td><a href="{url}">CSV ({row["bytes"]/1e6:.1f} MB)</a></td>'
                    f'<td><a href="{url}.gz">gzip ({row["gzip_bytes"]/1e6:.1f} MB)</a></td></tr>')
    page = f'''<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Correspondence CSV downloads · ECSpect</title><style>body{{font:1rem/1.5 system-ui;max-width:60rem;margin:2rem auto;padding:0 1rem}}
table{{border-collapse:collapse}}td,th{{text-align:left;padding:.45rem;border-bottom:1px solid #bbb}}.scroll{{overflow:auto}}</style>
<main><a href="../">ECSpect catalogue</a><h1>Correspondence CSV downloads</h1>
<p>Choose field correspondences to trace an OCSF source path to its ECSpect target, conditions, provenance and diagnostics.
Group and class files describe the declarations and class routes. Each gzip file expands to the corresponding CSV.</p>
<div class="scroll"><table><thead><tr><th>OCSF</th><th>Export</th><th>Data rows</th><th>Plain CSV</th><th>Compressed</th></tr></thead>
<tbody>{''.join(rows)}</tbody></table></div><p><a href="{escape(release)}csv-manifest.json">Headers, row counts and SHA-256 digests (JSON)</a></p><p><a href="{escape(manifest_url, quote=True)}">Machine-readable catalogue manifest (JSON)</a></p></main></html>'''
    return page.encode()


def add_file(archive, name, data):
    entry = tarfile.TarInfo(name)
    entry.size = len(data)
    entry.mode = 0o644
    # USTAR can split long paths into prefix/name without a second header.
    try:
        entry.tobuf(tarfile.USTAR_FORMAT)
        archive.format = tarfile.USTAR_FORMAT
    except ValueError:
        archive.format = tarfile.PAX_FORMAT
    archive.addfile(entry, io.BytesIO(data))
    return entry.size


def document_tree(git_dir, commit):
    raw = subprocess.check_output(["git", "-C", git_dir, "ls-tree", "-rz", commit])
    files = {}
    for entry in raw.split(b"\0"):
        if entry:
            info, path = entry.split(b"\t", 1)
            mode, kind, oid = info.split()
            if (mode, kind) != (b"100644", b"blob"):
                raise ValueError(f"Unexpected document Git entry {path!r}")
            files["okf/" + path.decode()] = oid.decode()
    return files


def verify_document(name, entry, stream, documents, manifest_sha256):
    if name == "okf/manifest.json":
        actual = hashlib.file_digest(stream, "sha256").hexdigest()
        if actual != manifest_sha256:
            raise ValueError("The bulk OKF manifest differs from its release asset")
        return
    blob = hashlib.sha1(f"blob {entry.size}\0".encode(), usedforsecurity=False)
    for block in iter(lambda: stream.read(1024 * 1024), b""):
        blob.update(block)
    if documents.pop(name, None) != blob.hexdigest():
        raise ValueError(f"Published raw source differs from the qualified archive: {name}")


def package(args):
    if not re.fullmatch(r"/(?:[a-zA-Z0-9._-]+/)*", args.base):
        raise ValueError("Invalid Pages base path")
    if not re.fullmatch(r"[a-zA-Z0-9._-]+/[a-zA-Z0-9._-]+", args.repository):
        raise ValueError("Invalid GitHub repository")
    if not re.fullmatch(r"[a-f0-9]{40}", args.documents_commit):
        raise ValueError("Expected the immutable document commit")
    styles = {}
    total = 0
    pages = 0
    release = f"https://github.com/{args.repository}/releases/download/{quote(args.csv_tag, safe='')}/"
    documents = document_tree(args.documents_git_dir, args.documents_commit)
    document_count = len(documents)
    manifest_seen = False
    raw = f"https://raw.githubusercontent.com/{args.repository}/{args.documents_commit}/"
    with tarfile.open(args.archive, "r|gz") as source, tarfile.open(args.output, "x:gz", compresslevel=2) as target:
        for name, entry in archive_files(source):
            if name.startswith("okf/"):
                verify_document(name, entry, source.extractfile(entry), documents, args.manifest_sha256)
                manifest_seen |= name == "okf/manifest.json"
                continue
            data = source.extractfile(entry).read()
            if name.endswith(".html"):
                pages += 1
                data = html_page(data, args.base, raw, args.manifest_url, styles, name == "index.html", name)
            if name in ("downloads/index.html", ".nojekyll") or name in styles:
                raise ValueError(f"Publication path collision: {name}")
            total += add_file(target, name, data)
        for name, css in styles.items():
            total += add_file(target, name, css)
        total += add_file(target, "downloads/index.html", downloads_page(json.loads(args.csv_manifest.read_bytes()), release, args.manifest_url))
        add_file(target, ".nojekyll", b"")
        block = tarfile.RECORDSIZE
        tar_bytes = ((target.offset + 1024 + block - 1) // block) * block
    if documents or not manifest_seen:
        args.output.unlink()
        raise ValueError("Qualified source inventory differs from the published document tree")
    if total > LIMIT or tar_bytes >= 10 * LIMIT or pages == 0:
        args.output.unlink()
        raise ValueError(f"Site has {pages} HTML files, {total:,} published bytes and a {tar_bytes:,}-byte tar")
    print(json.dumps({"qualified_html_pages": pages, "published_bytes": total, "tar_bytes": tar_bytes,
                      "shared_stylesheets": len(styles), "documents_commit": args.documents_commit,
                      "verified_raw_documents": document_count, "bulk_manifest_sha256": args.manifest_sha256}))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="action", required=True)
    source = sub.add_parser("sources", help="write the exact raw documents to a disposable bare Git repository")
    source.add_argument("--archive", required=True, type=Path)
    source.add_argument("--git-dir", required=True, type=Path)
    source.add_argument("--manifest", required=True, type=Path, help="new file for the bulk OKF manifest release asset")
    source.add_argument("--epoch", required=True, type=int, help="qualified source commit timestamp")
    site = sub.add_parser("site", help="create the Pages archive, retaining every HTML route")
    site.add_argument("--archive", type=Path, required=True)
    site.add_argument("--output", type=Path, required=True)
    site.add_argument("--base", required=True)
    site.add_argument("--repository", required=True)
    site.add_argument("--documents-commit", required=True)
    site.add_argument("--documents-git-dir", required=True, type=Path)
    site.add_argument("--manifest-sha256", required=True)
    site.add_argument("--manifest-url", required=True)
    site.add_argument("--csv-manifest", type=Path, required=True)
    site.add_argument("--csv-tag", required=True)
    args = parser.parse_args()
    if args.action == "sources":
        publish_sources(args)
    else:
        package(args)


if __name__ == "__main__":
    main()
