import assert from 'node:assert/strict';
import { mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { readPinnedSchema } from './schema-dictionary.mjs';
import { mappingScope } from './schema-mapping-scope.mjs';

export async function checkMappingScope(page, base, version, capture) {
  const schema = readPinnedSchema('../reference/ocsf/' + version + '.ncl',version);
  const scope = mappingScope().get(version);
  const result = {};
  for (const section of ['classes','objects']) {
    await page.goto(new URL('versions/' + version + '/' + section + '/',base).href);
    assert.equal(await page.locator('h1').innerText(),'ECSpect ' + section);
    assert.match(await page.locator('h1 + p').innerText(),/Compatible with OCSF .*ECS field mappings/);
    const list = page.locator('.scope-list');
    const deprecated = list.getByRole('checkbox',{name:'Show deprecated',exact:true});
    const unsupported = list.getByRole('checkbox',{name:'Show unsupported (OCSF only)',exact:true});
    assert.equal(await deprecated.isChecked(),false);
    assert.equal(await unsupported.isChecked(),false);
    const counts = [];
    for (const [showDeprecated,showUnsupported] of [[false,false],[true,false],[false,true],[true,true]]) {
      await deprecated.setChecked(showDeprecated);
      await unsupported.setChecked(showUnsupported);
      const expected = Object.entries(schema[section]).filter(([name,record]) =>
        (showDeprecated || !record['@deprecated']) && (showUnsupported || scope.mapped[section + '/' + name]));
      const links = list.locator('li:visible > a');
      assert.deepEqual((await links.allTextContents()).sort(),expected.map(([,record]) => record.caption).sort());
      assert.equal(await list.locator('[aria-live] span:visible').innerText(),'Showing ' + expected.length + ' of ' + Object.keys(schema[section]).length + ' OCSF ' + section + '.');
      assert.equal(await list.locator('section:visible').evaluateAll(groups => groups.every(group =>
        [...group.querySelectorAll('li')].some(item => item.getClientRects().length))),true);
      for (const [key,label] of Object.entries(scope.owners)) {
        if (!key.startsWith(section + '/')) continue;
        const row = list.locator('li').filter({has:page.locator('a[href$="/' + key + '/"]')});
        assert.match(await row.textContent(),/Unsupported by ECSpect/);
        assert.equal(await row.isVisible(),showUnsupported && (showDeprecated || !schema[section][key.slice(section.length+1)]['@deprecated']),key + ' ' + label);
      }
      counts.push(expected.length);
      if (capture && !showDeprecated) {
        mkdirSync(capture,{recursive:true});
        await page.screenshot({path:join(capture,version + '-' + section + (showUnsupported ? '-including-unsupported' : '-default') + '.png')});
      }
    }
    result[section]=counts;
  }
  return result;
}
