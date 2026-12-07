import assert from 'node:assert/strict';
import test from 'node:test';
import { createMarkdownProcessor } from '@astrojs/markdown-remark';
import { isMappingEvidence, mappingEvidenceOptions } from './mapping-evidence.mjs';

test('selects only numbered mapping evidence under the deployment base', () => {
  const relative = 'correspondences/' + 'a'.repeat(64) + '/rows/42/';
  for (const base of ['/', '/ecspect/']) {
    assert.equal(isMappingEvidence(base + relative, base), true);
    for (const other of ['correspondences/', relative + 'extra/', relative.replace('/rows/', '/'), 'objects/' + relative]) {
      assert.equal(isMappingEvidence(base + other, base), false);
    }
  }
  assert.equal(isMappingEvidence('/other/' + relative, '/ecspect/'), false);
});

test('preserves the literal fenced evidence, link and keyboard access with no token spans', async () => {
  const value = '  {"label":"</code><script>1 & 2</script>","id":"9007199254740993"}\n\n';
  const markdown = '[Source](/evidence/source.md)\n\n```json\n' + value + '\n```';
  const highlighted = await createMarkdownProcessor();
  const plain = await createMarkdownProcessor(mappingEvidenceOptions);
  const old = (await highlighted.render(markdown)).code;
  const html = (await plain.render(markdown)).code;
  const codeText = markup => markup.match(/<code>([\s\S]*?)<\/code>/)[1].replace(/<\/?span\b[^>]*>/g, '');
  assert.equal(codeText(html), codeText(old));
  assert.equal(codeText(html).replaceAll('&#x3C;', '<').replaceAll('&#x26;', '&'), value);
  assert.match(html, /<pre [^>]*tabindex="0"[^>]*><code>/);
  assert.match(html, /<a href="\/evidence\/source.md">Source<\/a>/);
  assert.doesNotMatch(html, /<span\b|<script\b/);
});
