"""Apply a version-first browser overlay to a verified ECSpect Pages release."""
import argparse
from collections import Counter
from functools import lru_cache
import gzip
import hashlib
from html import escape, unescape
from html.parser import HTMLParser
import io
import json
import os
from pathlib import Path, PurePosixPath
import re
import tarfile
import tempfile
from urllib.parse import unquote, urljoin, urlsplit


SITE_LIMIT = 1_000_000_000
ARTIFACT_LIMIT = 10_000_000_000
FILTER = re.compile(r'_astro/schema-field-filter-([0-9a-f]{12})[.]mjs')
SCRIPTS = re.compile(rb'''<script\b[^>]*?\ssrc\s*=\s*(["'])(.*?)\1[^>]*>''', re.I | re.S)
MAIN = re.compile(rb'<main\b[^>]*>.*?</main\s*>', re.I | re.S)
HEADER = re.compile(rb'<header\b[^>]*>.*?</header\s*>', re.I | re.S)
FOOTER = re.compile(rb'<footer\b[^>]*>.*?</footer\s*>', re.I | re.S)
ANCHOR = re.compile(rb'<a\b([^>]*)>(.*?)</a\s*>', re.I | re.S)
HREF = re.compile(rb'''\bhref\s*=\s*(["'])(.*?)\1''', re.I | re.S)
RECONSTRUCTION = re.compile(rb'<p\b(?=[^>]*\bclass=["\']status["\'])[^>]*>\s*Reconstruction\b[^<]*</p\s*>', re.I)
HEAD = re.compile(rb'<head\b[^>]*>.*?</head\s*>', re.S | re.I)
BODY_TAG = re.compile(rb'<body\b[^>]*>', re.I)
LINK_TAG = re.compile(rb'<link\b(?:[^>"\']|"[^"]*"|\'[^\']*\')*>', re.I)
BROWSER_CSS = re.compile(r'schema-browser-[0-9a-f]{12}[.]css')
SOURCE_LABELS = {'source okf', 'source nickel', 'json source', 'source json', 'okf source', 'nickel source'}


def safe_name(name):
    name = name.removeprefix('./')
    path = PurePosixPath(name)
    if (not path.name or path.is_absolute() or path.as_posix() != name or '..' in path.parts
            or '\\' in name or any(ord(c) < 32 or ord(c) == 127 for c in name)):
        raise ValueError(f'Unsafe archive name {name!r}')
    return name


class Tree:
    def __init__(self):
        self.files = set()
        self.dirs = set()

    def add(self, name, directory=False):
        if name in self.files or (not directory and name in self.dirs):
            raise ValueError(f'Archive path collision at {name}')
        parents = name.split('/')[:-1]
        for i in range(len(parents)):
            parent = '/'.join(parents[:i + 1])
            if parent in self.files:
                raise ValueError(f'File used as a directory at {parent}')
            self.dirs.add(parent)
        (self.dirs if directory else self.files).add(name)


def members(archive, tree=None):
    if tree is None:
        tree = Tree()
    for entry in archive:
        if entry.isdir() and entry.name in ('.', './'):
            continue
        name = safe_name(entry.name)
        if not (entry.isfile() or entry.isdir()):
            raise ValueError(f'Unsupported archive entry {name}')
        tree.add(name, entry.isdir())
        if entry.isfile():
            yield name, entry
        # All input and output reads walk forward. Old TarInfo objects are expendable.
        archive.members.clear()


def overlay_content(root):
    root = Path(root)
    if root.is_symlink() or not root.is_dir():
        raise ValueError('Expected an overlay directory')
    paths = {}
    for folder, dirs, names in os.walk(root):
        for item in dirs + names:
            path = Path(folder) / item
            if path.is_symlink():
                raise ValueError(f'Symbolic link in overlay: {path}')
        for item in names:
            path = Path(folder) / item
            name = safe_name(path.relative_to(root).as_posix())
            if not path.is_file() or not (name == 'browser-nav.json' or name.endswith(('.html', '.css')) or FILTER.fullmatch(name)):
                raise ValueError(f'Unexpected overlay file {name}')
            paths[name] = path
    if 'browser-nav.json' not in paths:
        raise ValueError('Missing browser-nav.json')
    descriptor = paths.pop('browser-nav.json').read_bytes()
    nav = json.loads(descriptor)
    css = [name for name in paths if name.endswith('.css')]
    if len(css) != 1 or not re.fullmatch(r'/(?:[A-Za-z0-9._-]+/)*', nav['base']):
        raise ValueError('The overlay must supply one shared stylesheet and a valid site base')
    if nav['latest'] not in nav['headers'] or not all(HEADER.fullmatch(v.strip().encode()) for v in nav['headers'].values()):
        raise ValueError('Invalid version-specific browser header')
    if not nav['footerLinks'].strip() or FOOTER.search(nav['footerLinks'].encode()):
        raise ValueError('Expected the inner HTML of the browser footer')
    footer = list(anchors(nav['footerLinks'].encode()))
    csv = [href for href, label in footer if 'csv' in label.casefold()]
    if (len(csv) != 1 or not re.fullmatch(r'https://github[.]com/[^/]+/[^/]+/releases/tag/[^?#]+', csv[0])
            or len(footer) != len({href for href, _ in footer})):
        raise ValueError('Expected unique footer destinations and one public GitHub CSV release')
    modules = [name for name in paths if FILTER.fullmatch(name)]
    if len(modules) > 1:
        raise ValueError('Expected at most one owner field filter module')
    return paths, nav, css[0], next(iter(modules), None), hashlib.sha256(descriptor).hexdigest()


def anchors(fragment):
    for match in ANCHOR.finditer(fragment):
        href = HREF.search(match[1])
        if href:
            url = unescape(href[2].decode())
            text = ' '.join(unescape(re.sub(rb'<[^>]+>', b'', match[2]).decode()).split())
            yield url, text


def is_csv_redirect(name, page, nav):
    if name != 'downloads/index.html' or b'<title>ECSpect CSV release</title>' not in page:
        return False
    csv, = [href for href, label in anchors(nav['footerLinks'].encode()) if 'csv' in label.casefold()]
    escaped = escape(csv, quote=True)
    if (f'<meta http-equiv="refresh" content="0;url={escaped}">'.encode() not in page
            or f'<link rel="canonical" href="{escaped}">'.encode() not in page
            or [href for href, _ in anchors(page)] != [csv]):
        raise ValueError('The public downloads redirect must resolve to the browser footer CSV release')
    return True


class TagAttributes(HTMLParser):
    def handle_starttag(self, tag, attrs):
        self.attributes = dict(attrs)


@lru_cache(maxsize=256)
def tag_attributes(tag):
    parser = TagAttributes()
    parser.attributes = {}
    parser.feed(tag.decode())
    parser.close()
    return parser.attributes


def old_context(page, name, base):
    header = HEADER.search(page)
    if header:
        if name == 'index.html':
            links = (tag_attributes(b'<a' + match[1] + b'>') for match in ANCHOR.finditer(header[0]))
            brands = [attrs.get('href') for attrs in links if 'brand' in (attrs.get('class') or '').split()]
            if brands != [base]:
                raise ValueError('Browser base differs from the qualified site home')
        footer = FOOTER.search(page)
        context = {}
        for fragment in (header, footer):
            if fragment:
                for href, label in anchors(fragment[0]):
                    if label.casefold() in SOURCE_LABELS:
                        context.setdefault(urljoin(base + name, href), (href, label))
        if context:
            return list(context.values())
        header_attrs = tag_attributes(header[0].split(b'>', 1)[0] + b'>')
        body = BODY_TAG.search(page)
        body_attrs = tag_attributes(body[0]) if body else {}
        if footer and 'schema-mast' in (header_attrs.get('class') or '').split():
            if 'schema-browser' in (body_attrs.get('class') or '').split() or name == 'downloads/index.html':
                return []
        raise ValueError(f'No contextual source in the qualified page at {name}')
    if name == 'downloads/index.html' and b'Correspondence CSV downloads' in page:
        return []
    raise ValueError(f'Unrecognised legacy layout at {name}')


def apply_browser_stylesheet(page, name, page_url, css_url, require_current=False):
    sheet = f'<link rel="stylesheet" href="{escape(css_url, quote=True)}">'.encode()
    head = HEAD.search(page)
    if head:
        start, end = head.span()
    elif name == 'downloads/index.html' and not require_current and (header := HEADER.search(page)):
        # The historical downloads page uses an implicit HTML head.
        start, end = 0, header.start()
    else:
        raise ValueError(f'Missing HTML head at {name}')
    current = urljoin(page_url, css_url)
    directory = current.rsplit('/', 1)[0] + '/'
    used = []
    def stylesheet(match):
        attrs = tag_attributes(match[0])
        if 'stylesheet' not in (attrs.get('rel') or '').lower().split():
            return match[0]
        href = urljoin(page_url, attrs.get('href') or '')
        if href != current and not (href.startswith(directory) and BROWSER_CSS.fullmatch(href[len(directory):])):
            return match[0]
        used.append(href)
        return sheet if len(used) == 1 else b''
    normalized = LINK_TAG.sub(stylesheet, page[start:end])
    if require_current and current not in used:
        raise ValueError(f'Browser overlay lacks its active stylesheet at {name}')
    if not used:
        close = normalized.lower().rindex(b'</head') if head else len(normalized)
        normalized = normalized[:close] + sheet + normalized[close:]
    return page[:start] + normalized + page[end:]


def with_context(footer, context, page_url):
    existing = {urljoin(page_url, href) for href, _ in anchors(footer)}
    missing = []
    for href, label in context:
        key = urljoin(page_url, href)
        if key not in existing:
            missing.append(f'<a href="{escape(href, quote=True)}">{escape(label)}</a>'.encode())
            existing.add(key)
    if not missing:
        return footer
    return re.sub(rb'</footer\s*>$', lambda _: b' ' + b' '.join(missing) + b'</footer>', footer, flags=re.I)


def record_destinations(main, name, page_url, base, destinations):
    for href, _ in anchors(main):
        url = urlsplit(urljoin(page_url, href))
        if url.netloc != 'pages.invalid':
            continue
        if not url.path.startswith(base):
            raise ValueError(f'Generated link leaves site base at {name}: {href}')
        path = unquote(url.path[len(base):])
        if url.path.endswith('/'):
            path += 'index.html'
        destinations.setdefault(path, name)


def update_field_breadcrumb(page, name, base, destinations):
    field = re.fullmatch(r'versions/([^/]+)/dictionary/(?:owners/(classes|objects)/(.+?)/)?fields/(.+)/index\.html', name)
    if not field:
        return page
    version, group, owner, attribute = field.groups()
    release = f'versions/{version}/'
    parent = release + (f'{group}/{owner}/' if owner else 'objects/')
    url = base + parent
    label = 'Objects in OCSF ' + version
    if owner:
        url += '#field-' + attribute
        label = 'Back to object' if group == 'objects' else 'Back to class'
    old = f'<p><a href="{base}{release}dictionary/">OCSF {version} dictionary</a></p>'.encode()
    link = f'<p><a href="{escape(url, quote=True)}">{escape(label)}</a></p>'.encode()
    destinations.setdefault(parent + 'index.html', name)
    return page.replace(old, link, 1)


def render(name, old, replacement, nav, css, module, destinations):
    parts = name.split('/')
    release = parts[1].removeprefix('ocsf-') if len(parts) > 2 and parts[0] == 'versions' else ''
    header = nav['headers'].get(release, nav['headers'][nav['latest']]).strip().encode()
    css_url = nav['base'] + css
    page_url = 'https://pages.invalid' + nav['base'] + name
    context = old_context(old, name, nav['base']) if old is not None else []
    if replacement is not None:
        page = replacement
        for match in SCRIPTS.finditer(page):
            source = unescape(match[2].decode())
            if 'schema-field-filter-' in source:
                if not module or urljoin(page_url, source) != 'https://pages.invalid' + nav['base'] + module:
                    raise ValueError(f'Page references an unknown field filter module at {name}')
                if (release not in nav['headers'] or len(parts) < 5
                        or parts[2] not in ('classes', 'objects') or parts[-1] != 'index.html'):
                    raise ValueError(f'Field filter script belongs on an owner page: {name}')
        foot = FOOTER.search(page)
        main = MAIN.search(page)
        if header not in page or not foot or not main or RECONSTRUCTION.search(page):
            raise ValueError(f'Incomplete browser overlay page {name}')
        record_destinations(main[0], name, page_url, nav['base'], destinations)
        seen = {urljoin(page_url, href) for href, _ in anchors(foot[0])}
        if any(urljoin(page_url, href) not in seen for href, _ in anchors(nav['footerLinks'].encode())):
            raise ValueError(f'Missing browser footer links at {name}')
        page = page[:foot.start()] + with_context(foot[0], context, page_url) + page[foot.end():]
        return apply_browser_stylesheet(page, name, page_url, css_url, require_current=True), len(context)
    footer = with_context(b'<footer>' + nav['footerLinks'].strip().encode() + b'</footer>', context, page_url)
    if name == 'downloads/index.html' and not HEADER.search(old):
        page, count = re.subn(rb'(<main\b[^>]*>)\s*<a\b[^>]*href="\.\./"[^>]*>ECSpect catalogue</a>', rb'\1', old, count=1)
        if count != 1 or page.count(b'</main>') != 1:
            raise ValueError('Unrecognised standalone downloads page')
        page = re.sub(rb'<main\b', lambda _: header + b'<main', page, count=1).replace(b'</main>', b'</main>' + footer, 1)
    else:
        page = HEADER.sub(lambda _: header, old, count=1)
        page, count = FOOTER.subn(lambda _: footer, page, count=1)
        if count != 1:
            raise ValueError(f'Missing legacy footer at {name}')
        page = RECONSTRUCTION.sub(b'', page, count=1)
        if release in nav.get('retiredAttributeIndexes', []):
            page = update_field_breadcrumb(page, name, nav['base'], destinations)
    return apply_browser_stylesheet(page, name, page_url, css_url), len(context)


class DigestReader:
    def __init__(self, stream):
        self.stream = stream
        self.digest = hashlib.sha256()

    def read(self, size):
        chunk = self.stream.read(size)
        self.digest.update(chunk)
        return chunk


def emit(target, name, size, stream):
    info = tarfile.TarInfo(name)
    info.size = size
    info.mode = 0o644
    reader = DigestReader(stream)
    try:
        info.tobuf(tarfile.USTAR_FORMAT)
        target.format = tarfile.USTAR_FORMAT
    except ValueError:
        target.format = tarfile.PAX_FORMAT
    target.addfile(info, reader)
    target.members.clear()
    return size, reader.digest.hexdigest()


def build_package(source, expected_sha, overlay, output):
    source, output = Path(source), Path(output)
    if not re.fullmatch(r'[0-9a-f]{64}', expected_sha):
        raise ValueError('Expected the SHA-256 of the qualified Pages archive')
    if output.exists() or output.is_symlink():
        raise FileExistsError(output)
    additions, nav, css, module, descriptor_hash = overlay_content(overlay)
    overlay_hashes = {'browser-nav.json': descriptor_hash}
    inventory = {}
    destinations = {}
    counter = Counter()
    out_tree = Tree()
    with source.open('rb') as original, tempfile.TemporaryDirectory(prefix='.browser-package-', dir=output.parent) as scratch:
        if hashlib.file_digest(original, 'sha256').hexdigest() != expected_sha:
            raise ValueError('Qualified Pages archive digest mismatch')
        original.seek(0)
        temporary = Path(scratch) / 'pages.tar.gz'
        with temporary.open('xb') as raw, gzip.GzipFile(filename='', fileobj=raw, mode='wb', compresslevel=2, mtime=0) as compressed, \
                tarfile.open(fileobj=compressed, mode='w|') as target, tarfile.open(fileobj=original, mode='r|gz') as old:
            for name, entry in members(old, out_tree):
                stream = old.extractfile(entry)
                if name.endswith('.html'):
                    overlay_page = additions.pop(name, None)
                    prior = stream.read()
                    if is_csv_redirect(name, prior, nav):
                        if overlay_page:
                            raise ValueError('Overlay would replace the public CSV redirect')
                        inventory[name] = emit(target, name, len(prior), io.BytesIO(prior))
                        counter['unchanged_csv_redirects'] += 1
                        continue
                    replacement = None
                    if overlay_page:
                        replacement = overlay_page.read_bytes()
                        overlay_hashes[name] = hashlib.sha256(replacement).hexdigest()
                    data, links = render(name, prior, replacement, nav, css, module, destinations)
                    counter['replaced_html' if overlay_page else 'updated_html'] += 1
                    counter['legacy_context_links'] += links
                    inventory[name] = emit(target, name, len(data), io.BytesIO(data))
                else:
                    if name == 'browser-nav.json':
                        raise ValueError(f'Overlay collides with retained asset {name}')
                    counter['unchanged_assets'] += 1
                    inventory[name] = emit(target, name, entry.size, stream)
                    existing = additions.pop(name, None)
                    if existing is not None:
                        with existing.open('rb') as asset:
                            overlay_hashes[name] = hashlib.file_digest(asset, 'sha256').hexdigest()
                        if inventory[name][1] != overlay_hashes[name]:
                            raise ValueError(f'Overlay collides with retained asset {name}')
            if counter['updated_html'] + counter['replaced_html'] == 0:
                raise ValueError('No HTML in qualified Pages archive')
            for name, path in sorted(additions.items()):
                out_tree.add(name)
                if name.endswith('.html'):
                    replacement = path.read_bytes()
                    overlay_hashes[name] = hashlib.sha256(replacement).hexdigest()
                    data, _ = render(name, None, replacement, nav, css, module, destinations)
                    inventory[name] = emit(target, name, len(data), io.BytesIO(data))
                    counter['added_html'] += 1
                else:
                    with path.open('rb') as stream:
                        inventory[name] = emit(target, name, path.stat().st_size, stream)
                    overlay_hashes[name] = inventory[name][1]
            if module and overlay_hashes[module][:12] != FILTER.fullmatch(module)[1]:
                raise ValueError('Field filter module digest differs from its name')
            tar_bytes = ((target.offset + 1024 + tarfile.RECORDSIZE - 1) // tarfile.RECORDSIZE) * tarfile.RECORDSIZE
        for destination, route in destinations.items():
            if destination not in inventory:
                raise ValueError(f'Missing local destination {destination} referenced by {route}')
        total = sum(size for size, _ in inventory.values())
        if total > SITE_LIMIT or tar_bytes >= ARTIFACT_LIMIT:
            raise ValueError(f'Pages size limit exceeded: {total:,} content bytes, {tar_bytes:,} tar bytes')
        verified = set()
        with tarfile.open(temporary, 'r|gz') as checked:
            for name, member in members(checked):
                actual = hashlib.file_digest(checked.extractfile(member), 'sha256').hexdigest()
                if (member.size, actual) != inventory.get(name):
                    raise ValueError(f'Published bytes differ at {name}')
                verified.add(name)
        if verified != inventory.keys():
            raise ValueError('Published archive file set differs from planned union')
        with temporary.open('rb') as stream:
            package_sha = hashlib.file_digest(stream, 'sha256').hexdigest()
        os.link(temporary, output)
    overlay_hash = hashlib.sha256(json.dumps(overlay_hashes, sort_keys=True, separators=(',', ':')).encode()).hexdigest()
    return dict(counter, verified_overlay_body_destinations=len(destinations), overlay_sha256=overlay_hash, source_archive_sha256=expected_sha, archive_sha256=package_sha, verified_files=len(verified),
                published_bytes=total, tar_bytes=tar_bytes, compressed_bytes=output.stat().st_size)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--archive', type=Path, required=True)
    parser.add_argument('--sha256', required=True)
    parser.add_argument('--overlay', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    print(json.dumps(build_package(args.archive, args.sha256, args.overlay, args.output), sort_keys=True))


if __name__ == '__main__':
    main()
