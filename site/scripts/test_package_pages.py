import hashlib
import io
from tarfile import TarInfo
import unittest

from package_pages import html_page, member_path, downloads_page, verify_document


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

    def test_externalizes_shared_css_and_keeps_field_links_and_verbatim_evidence(self):
        styles = {}
        html = (b'<style>a{color:red}</style><nav></nav><article><a href="/ecspect/okf/test.md">source</a>'
                b'<pre>/ecspect/okf/test.md</pre><a href="/ecspect/versions/#value-4">High</a></article>')
        page = html_page(html, '/ecspect/', 'https://raw.example/commit/', 'https://release.example/manifest',
                         styles, home=False)
        self.assertIn(b'href="https://raw.example/commit/test.md"', page)
        self.assertIn(b'<pre>/ecspect/okf/test.md</pre>', page)
        self.assertIn(b'/ecspect/versions/#value-4', page)
        self.assertEqual(list(styles.values()), [b'a{color:red}'])
        self.assertNotIn(b'<style>', page)

    def test_rejects_parent_paths_and_links_downloads_without_javascript(self):
        with self.assertRaises(ValueError):
            member_path('./a/../../outer')
        self.assertEqual(member_path('./classes/test/index.html'), 'classes/test/index.html')
        doc = downloads_page({'exports':[{'name':'1.10.0-field-correspondences.csv','rows':123,'bytes':1000,
                                          'gzip_bytes':40,'version':'1.10.0'}]}, 'https://github.com/a/b/releases/download/x/')
        self.assertIn(b'1.10.0-field-correspondences.csv.gz', doc)
        self.assertIn(b'1.10.0-field-correspondences.csv"', doc)
        self.assertIn(b'123', doc)
