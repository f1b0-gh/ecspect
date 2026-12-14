import hashlib
import io
import json
from pathlib import Path
import tarfile
import tempfile
import unittest

from repackage_browser import build_package


LEGACY = (b'<!doctype html><html><head><title>Field</title></head><body>'
          b'<a href="#content">Skip</a><header data-astro-cid-aa><a class="brand" href="/ecspect/">ECSpect</a>'
          b'<nav data-astro-cid-aa><a href="/ecspect/catalogue/">Definitions</a>'
          b'<a href="../proof.json#item" data-astro-cid-aa>JSON source</a></nav></header>'
          b'<main id="content"><p class="status" data-astro-cid-aa>Reconstruction &middot; old</p>'
          b'<p class="status">Actual qualification</p><article><pre>proof  x</pre></article></main>'
          b'<footer data-astro-cid-aa>Nickel is the catalogue source.</footer></body></html>')
DOWNLOADS = (b'<!doctype html><html><head><title>Downloads</title></head><body><main>'
             b'<a href="../">ECSpect catalogue</a><h1>Correspondence CSV downloads</h1>'
             b'<a href="https://github.com/f1b0-gh/ecspect/releases/download/csv/data.csv">CSV</a></main></body></html>')
CSS = '_astro/schema-browser-' + hashlib.sha256(b'nav{display:flex}').hexdigest()[:12] + '.css'
RELEASE = 'https://github.com/f1b0-gh/ecspect/releases/tag/crosswalk-e4c4576e'


def archive(path, rows):
    with tarfile.open(path, 'w:gz') as tar:
        for name, data in rows:
            entry = tarfile.TarInfo(name)
            if data is None:
                entry.type = tarfile.SYMTYPE
                entry.linkname = 'target'
                tar.addfile(entry)
            else:
                entry.size = len(data)
                tar.addfile(entry, io.BytesIO(data))
    return hashlib.sha256(path.read_bytes()).hexdigest()


class BrowserPackageTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.source = self.root / 'pages.tgz'
        self.destination = self.root / 'published.tgz'
        self.overlay = self.root / 'overlay'
        self.overlay.mkdir()
        self.nav = {'base': '/ecspect/', 'latest': '1.10.0', 'headers': {
            v: ('<header class="schema-mast"><a class="brand" href="/ecspect/">ECSpect</a>'
                f'<nav><a href="/ecspect/versions/{v}/">OCSF {v}</a></nav></header>') for v in ['1.9.0','1.10.0']},
                    'footerLinks': '<a href="'+RELEASE+'">Download CSVs</a>'}
        (self.overlay/'browser-nav.json').write_text(json.dumps(self.nav))
        (self.overlay/'_astro').mkdir()
        (self.overlay/CSS).write_bytes(b'nav{display:flex}')

    def full(self, version, text, source=False):
        context = '<a href="../proof.json#item">JSON source</a>' if source else ''
        return ('<!doctype html><html><head><link rel="stylesheet" href="/ecspect/'+CSS+'"></head><body class="schema-browser">' +
                self.nav['headers'][version]+'<main>'+text+'</main><footer>'+self.nav['footerLinks']+context+'</footer></body></html>').encode()

    def test_preserves_union_sources_csv_links_and_unchanged_assets(self):
        overlay_page = self.overlay/'versions/1.9.0/index.html'
        overlay_page.parent.mkdir(parents=True)
        overlay_page.write_bytes(self.full('1.9.0','Revised index', True))
        (self.overlay/'index.html').write_bytes(self.full('1.10.0','New home'))
        asset = bytes(range(256))*3000
        old_route = 'versions/1.9.0/classes/index.html'
        src = archive(self.source, [(old_route,LEGACY),('versions/1.9.0/index.html',LEGACY),('classes/index.html',LEGACY),
                                    ('downloads/index.html',DOWNLOADS),('asset.bin',asset),('.nojekyll',b'')])
        report = build_package(self.source, src, self.overlay, self.destination)
        with tarfile.open(self.destination) as result:
            self.assertEqual(len(result.getnames()),len(set(result.getnames())))
            self.assertEqual(set(result.getnames()),{old_route,'versions/1.9.0/index.html','classes/index.html','downloads/index.html','index.html','asset.bin','.nojekyll',CSS})
            self.assertEqual(result.extractfile('asset.bin').read(),asset)
            old = result.extractfile(old_route).read()
            self.assertIn(b'OCSF 1.9.0',old)
            self.assertIn(b'<pre>proof  x</pre>',old)
            self.assertIn(b'<p class="status">Actual qualification</p>',old)
            self.assertNotIn(b'Reconstruction',old)
            self.assertNotIn(b'Definitions',old)
            self.assertEqual(old.count(b'../proof.json#item'),1)
            self.assertIn(b'../proof.json#item',old.split(b'<footer')[1])
            self.assertIn(('/ecspect/' + CSS).encode(),old)
            self.assertIn(b'OCSF 1.10.0',result.extractfile('classes/index.html').read())
            self.assertEqual(result.extractfile('versions/1.9.0/index.html').read(),overlay_page.read_bytes())
            self.assertIn(b'https://github.com/f1b0-gh/ecspect/releases/download/csv/data.csv',result.extractfile('downloads/index.html').read())
        self.assertEqual(report['verified_files'],8)
        self.assertEqual(report['source_archive_sha256'],src)

    def test_rejects_bad_pin_traversal_duplicate_link_and_file_directory_collisions(self):
        for rows, alter in [([('index.html',LEGACY)],True),([('../escape',b'x')],False),([('/escape',b'x')],False),
                            ([('name',b'x'),('./name',b'y')],False),([('link',None)],False),
                            ([('section',b'x'),('section/index.html',LEGACY)],False),([(CSS,b'upstream')],False)]:
            with self.subTest(rows=[p for p,d in rows]):
                sha = archive(self.source,rows)
                with self.assertRaises((ValueError,FileExistsError)):
                    build_package(self.source,'0'*64 if alter else sha,self.overlay,self.destination)
                self.assertFalse(self.destination.exists())

    def test_missing_source_in_replacement_is_retained_and_incomplete_navigation_fails(self):
        pin = archive(self.source,[('index.html',LEGACY)])
        (self.overlay/'index.html').write_bytes(self.full('1.10.0','Replacement'))
        build_package(self.source,pin,self.overlay,self.destination)
        with tarfile.open(self.destination) as result:
            page = result.extractfile('index.html').read()
            self.assertEqual(page.count(b'../proof.json#item'),1)
        self.destination.unlink()
        (self.overlay/'index.html').write_bytes(b'<html><main>Incomplete replacement</main></html>')
        with self.assertRaises(ValueError):
            build_package(self.source,pin,self.overlay,self.destination)

    def test_expands_standalone_downloads_with_implicit_head_and_body(self):
        page = DOWNLOADS.replace(b'<head>', b'').replace(b'</head><body>', b'').replace(b'</body>', b'')
        pin = archive(self.source, [('downloads/index.html', page)])
        build_package(self.source, pin, self.overlay, self.destination)
        with tarfile.open(self.destination) as result:
            data = result.extractfile('downloads/index.html').read()
        self.assertIn(b'<header class="schema-mast">', data)
        self.assertIn(('/ecspect/' + CSS).encode(), data)
        self.assertIn(b'https://github.com/f1b0-gh/ecspect/releases/download/csv/data.csv', data)
        self.assertNotIn(b'>ECSpect catalogue</a>', data)

    def test_retains_canonical_public_github_download_redirect(self):
        redirect = (f'<!doctype html><html lang="en"><meta charset="utf-8"><title>ECSpect CSV release</title>'
                    f'<link rel="canonical" href="{RELEASE}"><meta http-equiv="refresh" content="0;url={RELEASE}">'
                    f'<p><a href="{RELEASE}">Download the correspondence CSVs on GitHub</a></p></html>').encode()
        pin = archive(self.source, [('index.html', LEGACY), ('downloads/index.html', redirect)])
        report = build_package(self.source, pin, self.overlay, self.destination)
        with tarfile.open(self.destination) as result:
            self.assertEqual(result.extractfile('downloads/index.html').read(), redirect)
        self.assertEqual(report['unchanged_csv_redirects'], 1)

    def test_requires_matching_public_base_and_one_csv_release_link(self):
        pin = archive(self.source, [('index.html', LEGACY)])
        base = dict(self.nav)
        for override in [
            {'base': '/another-project/'}, {'footerLinks': '<a href="/elsewhere/">How it works</a>'},
            {'footerLinks': self.nav['footerLinks'] * 2},
            {'footerLinks': '<a href="https://elsewhere.test/data.csv">CSV downloads</a>'},
        ]:
            with self.subTest(override=override):
                (self.overlay / 'browser-nav.json').write_text(json.dumps(base | override))
                with self.assertRaises(ValueError):
                    build_package(self.source, pin, self.overlay, self.destination)
                self.assertFalse(self.destination.exists())

    def test_republish_preserves_prior_sources_and_yields_an_identical_archive(self):
        (self.overlay / 'index.html').write_bytes(self.full('1.10.0', 'Browse'))
        owner = self.overlay / 'versions/1.10.0/objects/aircraft/index.html'
        owner.parent.mkdir(parents=True)
        owner.write_bytes(self.full('1.10.0', 'Aircraft'))
        pin = archive(self.source, [('index.html', LEGACY), ('classes/index.html', LEGACY)])
        first = build_package(self.source, pin, self.overlay, self.destination)
        again = self.root / 'again.tgz'
        replay = build_package(self.destination, first['archive_sha256'], self.overlay, again)
        self.assertEqual(first['archive_sha256'], replay['archive_sha256'])
        self.assertEqual(first['overlay_sha256'], replay['overlay_sha256'])

        stylesheet = self.overlay / CSS
        stylesheet.unlink()
        new_css = '_astro/schema-browser-' + hashlib.sha256(b'new rules').hexdigest()[:12] + '.css'
        (self.overlay / new_css).parent.mkdir(exist_ok=True)
        (self.overlay / new_css).write_bytes(b'new rules')
        for page in [self.overlay / 'index.html', owner]:
            page.write_bytes(page.read_bytes().replace(CSS.encode(), new_css.encode()))
        changed = self.root / 'changed.tgz'
        build_package(self.destination, first['archive_sha256'], self.overlay, changed)
        with tarfile.open(changed) as release:
            page = release.extractfile('classes/index.html').read()
            self.assertEqual(page.count(new_css.encode()), 1)
            self.assertNotIn(CSS.encode(), page)
            self.assertEqual(page.count(b'../proof.json#item'), 1)
            self.assertEqual(release.extractfile('index.html').read().count(b'../proof.json#item'), 1)
            self.assertEqual(release.extractfile(CSS).read(), b'nav{display:flex}')

    def test_upgrade_combines_reordered_header_and_footer_sources(self):
        page = self.full('1.10.0', 'New home', source=True).replace(
            b'<header class="schema-mast">', b'<header data-astro-cid-x class="wide schema-mast">')
        page = page.replace(b'</nav>', b'<a href="other.json">JSON source</a></nav>')
        (self.overlay / 'index.html').write_bytes(self.full('1.10.0', 'Next'))
        pin = archive(self.source, [('index.html', page)])
        build_package(self.source, pin, self.overlay, self.destination)
        with tarfile.open(self.destination) as result:
            footer = result.extractfile('index.html').read().split(b'<footer>')[1]
            self.assertEqual(footer.count(b'other.json'), 1)
            self.assertEqual(footer.count(b'../proof.json#item'), 1)

    def test_browser_stylesheet_uses_actual_head_links(self):
        current = ('/ecspect/' + CSS).encode()
        alternate = b'/ecspect/_astro/schema-browser-000000000000.css'
        links = (b'<link data-other href="' + alternate + b'" rel="stylesheet">'
                 b'<link rel="stylesheet" href="' + alternate + b'">')
        retained = LEGACY.replace(b'</head>', links + b'</head>')
        pin = archive(self.source, [('classes/index.html', retained)])
        build_package(self.source, pin, self.overlay, self.destination)
        with tarfile.open(self.destination) as result:
            page = result.extractfile('classes/index.html').read()
            self.assertNotIn(alternate, page)
            self.assertEqual(page.count(current), 1)
        self.destination.unlink()
        bogus = self.full('1.10.0', current.decode()).replace(b'<link rel="stylesheet" href="' + current + b'">', b'')
        (self.overlay / 'index.html').write_bytes(bogus)
        with self.assertRaisesRegex(ValueError, 'stylesheet'):
            build_package(self.source, pin, self.overlay, self.destination)

    def test_old_field_links_return_to_the_same_release_owner(self):
        version = '1.9.0'
        prefix = 'versions/' + version + '/'
        root = '/ecspect/' + prefix
        self.nav['retiredAttributeIndexes'] = [version]
        (self.overlay / 'browser-nav.json').write_text(json.dumps(self.nav))
        old = f'<p><a href="{root}dictionary/">OCSF {version} dictionary</a></p>'.encode()
        generic = prefix + 'dictionary/fields/name/index.html'
        field = prefix + 'dictionary/owners/objects/device/fields/type_id/index.html'
        detail = LEGACY.replace(b'<article>', b'<article><h1>Field</h1>' + old)
        pin = archive(self.source, [(generic, detail), (field, detail), (prefix + 'objects/index.html', LEGACY),
                                   (prefix + 'objects/device/index.html', LEGACY)])
        build_package(self.source, pin, self.overlay, self.destination)
        with tarfile.open(self.destination) as result:
            obj = result.extractfile(field).read()
            self.assertIn(f'href="{root}objects/device/#field-type_id">Back to object</a>'.encode(), obj)
            self.assertIn(f'href="{root}objects/">Objects in OCSF {version}</a>'.encode(), result.extractfile(generic).read())
            self.assertNotIn(old, obj)

    def test_scopes_prefixed_version_routes_to_their_own_release(self):
        old = 'versions/ocsf-1.9.0/deprecations/attributes/old/index.html'
        comparison = 'versions/ocsf-1.9.0-to-1.10.0/classes/index.html'
        other = 'versions/ocsf-0.1.0/deprecations/index.html'
        pin = archive(self.source, [(old, LEGACY), (comparison, LEGACY), (other, LEGACY)])
        build_package(self.source, pin, self.overlay, self.destination)
        with tarfile.open(self.destination) as result:
            self.assertIn(self.nav['headers']['1.9.0'].encode(), result.extractfile(old).read())
            for route in [comparison, other]:
                self.assertIn(self.nav['headers']['1.10.0'].encode(), result.extractfile(route).read())

    def test_scopes_optional_content_addressed_module_to_owner_detail_pages(self):
        pin = archive(self.source, [('index.html', LEGACY)])
        code = b'document.getElementById("filter").focus()'
        hashed = hashlib.sha256(code).hexdigest()[:12]
        module = f'_astro/schema-field-filter-{hashed}.mjs'
        module_file = self.overlay / module
        module_file.parent.mkdir(exist_ok=True)
        module_file.write_bytes(code)
        script = f'<script type="module" src="/ecspect/{module}"></script>'.encode()
        owner = 'versions/1.9.0/classes/authentication/index.html'
        path = self.overlay / owner
        path.parent.mkdir(parents=True)
        page = self.full('1.9.0', 'Fields').replace(b'</body>', script + b'</body>')
        path.write_bytes(page)
        build_package(self.source, pin, self.overlay, self.destination)
        with tarfile.open(self.destination) as result:
            self.assertEqual(result.extractfile(module).read(), code)
            self.assertIn(script, result.extractfile(owner).read())
            self.assertNotIn(script, result.extractfile('index.html').read())
        self.destination.unlink()
        (self.overlay / 'index.html').write_bytes(self.full('1.10.0', 'Home').replace(b'</body>', script + b'</body>'))
        with self.assertRaisesRegex(ValueError, 'owner'):
            build_package(self.source, pin, self.overlay, self.destination)
        (self.overlay / 'index.html').unlink()
        module_file.write_bytes(code + b' different')
        with self.assertRaisesRegex(ValueError, 'digest'):
            build_package(self.source, pin, self.overlay, self.destination)
        module_file.unlink()
        with self.assertRaisesRegex(ValueError, 'module'):
            build_package(self.source, pin, self.overlay, self.destination)

    def test_requires_existing_local_destinations_for_generated_content(self):
        pin = archive(self.source, [('index.html', LEGACY)])
        owner = 'versions/1.10.0/objects/aircraft/index.html'
        path = self.overlay / owner
        path.parent.mkdir(parents=True)
        path.write_bytes(self.full('1.10.0', '<a href="/ecspect/objects/aircraft/#fields">ECS mappings</a>'))
        with self.assertRaisesRegex(ValueError, 'objects/aircraft/index[.]html'):
            build_package(self.source, pin, self.overlay, self.destination)
        self.assertFalse(self.destination.exists())
        pin = archive(self.source, [('index.html', LEGACY), ('objects/aircraft/index.html', LEGACY)])
        report = build_package(self.source, pin, self.overlay, self.destination)
        self.assertEqual(report['verified_overlay_body_destinations'], 1)

    def test_rejects_an_overlay_symlink(self):
        (self.overlay / 'alias.html').symlink_to(self.source)
        pin = archive(self.source, [('index.html', LEGACY)])
        with self.assertRaisesRegex(ValueError, 'Symbolic link'):
            build_package(self.source, pin, self.overlay, self.destination)
        self.assertFalse(self.destination.exists())


if __name__ == '__main__':
    unittest.main()
