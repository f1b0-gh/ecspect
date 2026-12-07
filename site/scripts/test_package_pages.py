import hashlib
import io
from tarfile import TarInfo
import unittest

from package_pages import html_page, member_path, downloads_redirect, verify_document


class PagesTests(unittest.TestCase):
    def test_site_refuses_another_document_snapshot(self):
        entry = TarInfo("okf/source.md")
        entry.size = 3
        expected = hashlib.sha1(b"blob 3\0abc", usedforsecurity=False).hexdigest()
        docs = {entry.name: expected}
        verify_document(entry.name, entry, io.BytesIO(b"abc"), docs, "")
        self.assertFalse(docs)
        with self.assertRaisesRegex(ValueError, "source differs"):
            verify_document(entry.name, entry, io.BytesIO(b"def"), {entry.name: expected}, "")
        with self.assertRaisesRegex(ValueError, "manifest differs"):
            verify_document("okf/manifest.json", entry, io.BytesIO(b"def"), {}, "0" * 64)

    def test_wrong_deployment_base_is_refused_and_relative_links_preserve_fragments(self):
        with self.assertRaisesRegex(ValueError, "base"):
            html_page(b'<a class="brand" href="/"></a><nav></nav>', "/ecspect/", "x/", "m", {}, home=True)
        page = html_page(b'<a href="/ecspect/correspondences/pin/rows/125/#field">field</a>', "/ecspect/", "x/", "m", {},
                         home=False, route="correspondences/pin/rows/124/index.html")
        self.assertIn(b'href="../125/#field"', page)

    def test_repeated_row_evidence_keeps_every_json_value_and_raw_source(self):
        import json
        from html import unescape
        import re
        data = (b'<article><pre><code>Natural language: keep  spaces.</code></pre>'
                b'<pre tabindex="0" style="overflow-x:auto"><code>{\n  "group": "native:ecs",'
                b'\n  "context": {\n    "value": "a  &amp;  &lt;/code&gt;",\n    "extra": null\n  }\n}</code></pre>'
                b'<a href="/ecspect/okf/row.md">Source OKF</a></article>')
        page = html_page(data, "/ecspect/", "https://raw/id/", "https://release/manifest", {}, False,
                         route="correspondences/pin/rows/125/index.html")
        content = re.search(rb'<code>(\{.*?\})</code>', page, re.S)[1]
        self.assertIn(b'\n"context": {"value":', content)
        self.assertEqual(json.loads(unescape(content.decode())),
                         {"group": "native:ecs", "context": {"value": "a  &  </code>", "extra": None}})
        self.assertIn(b'Natural language: keep  spaces.', page)
        self.assertIn(b'https://raw/id/row.md', page)

    def test_externalizes_shared_css_and_keeps_field_links_and_verbatim_evidence(self):
        styles = {}
        html = (b'<style>a{color:red}</style><nav></nav><article><a href="/ecspect/okf/test.md">source</a>'
                b'<pre>href="/ecspect/okf/test.md"</pre><a href="/ecspect/versions/#value-4">High</a></article>')
        page = html_page(html, '/ecspect/', 'https://raw.example/commit/', 'https://release.example/manifest',
                         styles, home=False)
        self.assertIn(b'href="https://raw.example/commit/test.md"', page)
        self.assertIn(b'<pre>href="/ecspect/okf/test.md"</pre>', page)
        self.assertIn(b'/ecspect/versions/#value-4', page)
        self.assertEqual(list(styles.values()), [b'a{color:red}'])
        self.assertNotIn(b'<style>', page)

    def test_home_and_existing_downloads_bookmarks_lead_to_the_csv_release(self):
        with self.assertRaises(ValueError):
            member_path('./a/../../outer')
        self.assertEqual(member_path('./classes/test/index.html'), 'classes/test/index.html')
        release = "https://github.com/a/b/releases/tag/crosswalk-test"
        home = html_page(b'<a class="brand" href="/ecspect/">Home</a><nav></nav>',
                         "/ecspect/", "https://raw/id/", "https://assets/manifest", {}, home=True,
                         csv_release=release)
        self.assertIn(f'<a href="{release}">CSV downloads</a>'.encode(), home)
        bookmark = downloads_redirect(release)
        self.assertIn(f'<meta http-equiv="refresh" content="0;url={release}">'.encode(), bookmark)
        self.assertIn(f'<a href="{release}">'.encode(), bookmark)
        self.assertNotIn(b".csv", bookmark)

    def test_public_manifest_preserves_source_fields_and_external_links_across_chunks(self):
        import json
        from pages_manifest import publish_manifest
        doc = {"url": "/ecspect/classes/", "sourceUrl": "/ecspect/okf/a%20b.md", "path": "a b.md",
               "text": "a" * 70000,
               "links": [{"url": "/ecspect/okf/source.ncl#frag", "href": "source.ncl#frag"},
                         {"url": "https://other.example/"}, {"href": "unresolved"}]}
        source = io.StringIO(json.dumps({"format": "okf-site-manifest", "documents": [doc, doc], "version": 1}))
        out = io.StringIO()
        count = publish_manifest(source, out, "/ecspect/", "https://site/ecspect/", "https://raw/id/", "https://assets/manifest.json")
        self.assertEqual(count, 2)
        row = json.loads(out.getvalue())["documents"][1]
        self.assertEqual(row["path"], "a b.md")
        self.assertEqual(row["sourceUrl"], "https://raw/id/a%20b.md")
        self.assertEqual(row["url"], "https://site/ecspect/classes/")
        self.assertEqual(row["links"][0], {"url": "https://raw/id/source.ncl#frag", "href": "source.ncl#frag"})
        self.assertEqual(row["links"][1:], doc["links"][1:])
