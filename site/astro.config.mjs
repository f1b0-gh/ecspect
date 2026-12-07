import { defineConfig } from 'astro/config';
import { okfIntegration } from '@astrokjs/astro';
import { knowledgeRoot } from './scripts/inputs.mjs';
export default defineConfig({
  output: 'static',
  build: { inlineStylesheets: 'never' },
  base: process.env.ECSPECT_SITE_BASE || '/',
  trailingSlash: 'always',
  publicDir: '.generated/public',
  integrations: [okfIntegration({root: knowledgeRoot, presentation: 'plain', graph: false, sqlite: false})],
});
