import test from 'node:test';
import assert from 'node:assert/strict';
import { prepareInventory } from './inventory-pages.mjs';

test('package and deprecation inventories keep every row with bounded initial rendering', async () => {
  for (const base of ['/', '/ecspect/']) {
    for (const kind of ['packages', 'deprecations']) {
      const count = kind === 'packages' ? 64 : 121;
      const input = {
        title: kind, url: `${base}${kind}/`, sourceUrl: `${base}okf/${kind}.md`,
        body: `# ${kind}\n\nDéclaration vérifiée, conversion non prouvée.\n\n` +
          '| Entrée | Provenance |\n| --- | --- |\n' +
          Array.from({ length: count }, (_, i) => `| [champ.${i}](${kind}/sha/${i}.md) | package.${i} |`).join('\n') + '\n',
      };
      const unchanged = JSON.stringify(input);
      const result = await prepareInventory(input, { base });
      assert.ok(result, `${kind} must use the paginated inventory`);
      assert.deepEqual(result.pages.map(page => page.count), kind === 'packages' ? [50, 14] : [50, 50, 21]);
      assert.equal(result.search.length, count);
      for (let i = 0; i < count; i++) {
        const page = result.pages[Math.floor(i / 50)];
        assert.equal(result.search[i].href, `${page.url}#entry-${i}`);
        assert.equal(result.search[i].label, `champ.${i}`);
        assert.ok(page.html.includes(`id="entry-${i}"`));
        assert.ok(page.html.includes('conversion non prouvée'));
      }
      assert.ok(!result.pages[0].html.includes('champ.50'));
      assert.equal(JSON.stringify(input), unchanged);
      input.body = `# ${kind}\n\n| Entrée | Provenance |\n| --- | --- |\n`;
      assert.equal((await prepareInventory(input, { base })).pages[0].count, 0);
    }
  }
});

test('package and deprecation detail provenance remains a single document', async () => {
  for (const base of ['/', '/ecspect/']) {
    for (const kind of ['packages', 'deprecations']) {
      assert.equal(await prepareInventory({
        title: kind, url: `${base}${kind}/sha/0/`, body: '# Fiche\n\nDéclaration exacte.\n',
      }, { base }), null);
    }
  }
});
