import { escape } from './schema-dictionary.mjs';

export const link = (url, label) => `<a href="${escape(url)}">${escape(label)}</a>`;
export const browserRoot = (base, version) => `${base}versions/${version}/`;

export function browserHeader(base, version) {
  const root = browserRoot(base, version);
  const items = [[root + 'classes/', 'Classes'], [root + 'objects/', 'Objects'], [root + 'dictionary/', 'Attributes']];
  items.push([root + 'observables/', 'Observables']);
  items.push([base + 'versions/', 'Compare releases'], [base + 'how-it-works/', 'How it works']);
  return `<header class="schema-mast"><a class="brand" href="${escape(base)}">ECSpect</a><nav aria-label="Main navigation">${items.map(([url,label]) => link(url,label)).join('')}</nav></header>`;
}

export function browserFooter(base) {
  return link(base + 'how-it-works/', 'How it works') + ' · ' + link('https://github.com/f1b0-gh/ecspect', 'GitHub');
}
