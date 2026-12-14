import assert from 'node:assert/strict';
import { mkdtemp, writeFile, rm } from 'node:fs/promises';
import { join } from 'node:path';
import test from 'node:test';
import { loadSite } from '@astrokjs/okf/site';
import { createMarkdownProcessor } from '@astrojs/markdown-remark';
import { literalUrlExamples } from './literal-url-examples.mjs';

test('OCSF inline code examples survive Astrok GFM autolinking from the exact native Markdown', async () => {
  const root = await mkdtemp(join(process.env.ECSPECT_TEST_RUN,'url-example-'));
  try {
    await writeFile(join(root,'index.md'),'# DNS\n\n- [DNS](dns.md)\n');
    const source = '---\ntitle: DNS\ntype: reference\n---\n\n# DNS\n\n| Attribute | Description |\n| --- | --- |\n' +
      '| hostname | For example: &lt;code&gt;www.example.com&lt;/code&gt;. |\n' +
      '| url | An ordinary [website](https://www.example.com) and an ordinary www.example.org link. |\n';
    await writeFile(join(root,'dns.md'),source);
    const site = await loadSite({root,strictLinks:true});
    const renderer = await createMarkdownProcessor({remarkPlugins:[literalUrlExamples]});
    const html = (await renderer.render(site.documents.find(doc => doc.path === 'dns.md').body)).code;
    assert.match(html,/For example: <code>www\.example\.com<\/code>\./);
    assert.doesNotMatch(html,/%3C\/code/i);
    assert.match(html,/<a href="https:\/\/www\.example\.com">website<\/a>/);
    assert.match(html,/<a href="http:\/\/www\.example\.org">www\.example\.org<\/a>/);
  } finally { await rm(root,{recursive:true,force:true}); }
});
