import { defineConfig } from 'astro/config';
import { okfIntegration } from '@astrokjs/astro';
import { fileURLToPath } from 'node:url';
import { join } from 'node:path';
import { browserInputs, writeBrowser } from './scripts/schema-browser.mjs';
import { knowledgeRoot, receipt } from './scripts/inputs.mjs';
export default defineConfig({
  output: 'static',
  build: { inlineStylesheets: 'never' },
  base: process.env.ECSPECT_SITE_BASE || '/',
  trailingSlash: 'always',
  publicDir: '.generated/public',
  integrations: [okfIntegration({root: knowledgeRoot, presentation: 'plain', graph: false, sqlite: false}), {
    name: 'ecspect-schema-browser',
    hooks: {
      'astro:build:done': ({dir}) => {
        // The Pages publisher adds the browser after archiving the native source links.
        if (process.env.ECSPECT_DEFER_SCHEMA_BROWSER === '1') return;
        const inputs = browserInputs(receipt,join(knowledgeRoot,'observables.md'));
        if (!inputs.available.length) return;
        writeBrowser(fileURLToPath(dir), {
          ...inputs, base:process.env.ECSPECT_SITE_BASE || '/',
          referenceRoot:join(knowledgeRoot,'sources/reference/ocsf'), csvRelease:process.env.ECSPECT_CSV_RELEASE,
        });
      },
    },
  }],
});
