import { readFileSync } from 'node:fs';
import { join } from 'node:path';

import { createHash } from 'node:crypto';

import { registeredPairs } from './release-pairs.mjs';

let registry;
export function officialReferences() {
  if (registry) return registry;
  const pins = new Map();
  for (const pair of registeredPairs()) {
    const { releases } = JSON.parse(readFileSync(join(pair.directory, 'ocsf-versions.json'), 'utf8'));
    for (const version of [pair.from_version, pair.to_version]) {
      const digest = releases[version]?.nickel_sha256;
      if (!/^[a-f0-9]{64}$/.test(digest) || (pins.has(version) && pins.get(version) !== digest)) {
        throw new Error('Missing or inconsistent OCSF reference pin for ' + version);
      }
      pins.set(version, digest);
    }
  }
  registry = pins;
  return pins;
}

// The operator serializes pinned compiled schemas as literal-only Nickel. Only
// quoted keys use '='. No imports, interpolation or expression evaluation.
export function decodeReference(bytes) {
  const json = bytes.toString().replace(/"(?:\\.|[^"\\])*"|=/gs, token => token === '=' ? ':' :
    token.replace(/\\(?:["\\nrt]|%\{|x[0-9a-f]{2})|%\{/gi, escape => {
      if (escape === '%{') throw new Error('Unescaped Nickel interpolation in data literal');
      if (escape === '\\%{') return '%{';
      return escape.startsWith('\\x') ? '\\u00' + escape.slice(2) : escape;
    }));
  return JSON.parse(json);
}

export const escape = value => String(value).replace(/[&<>"']/g, ch =>
  ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[ch]);

// Descriptions contain upstream markup. Preserve its text, never execute it.
export function description(value) {
  return String(value || '').replace(/<\/(?:p|div|li)>|<br\s*\/?>/gi,' ')
    .replace(/<[^>]+>/g, '').replace(/&(?:lt|gt|amp|quot|#39);/g, ch =>
      ({ '&lt;':'<', '&gt;':'>', '&amp;':'&', '&quot;':'"', '&#39;':"'" })[ch]).trim();
}

const pointerKey = key => key.replaceAll('~', '~0').replaceAll('/', '~1');
const segment = name => name.split('/').map(encodeURIComponent).join('/');
export const dictionaryRoot = (base, version) => `${base}versions/${encodeURIComponent(version)}/dictionary/`;
export function fieldSource(version) { return `sources/reference/ocsf/${version}.ncl`; }

export function dictionary(schema, version, base) {
  if (schema.version !== version) throw new Error('OCSF dictionary release differs from the native export');
  const root = dictionaryRoot(base, version);
  const fields = schema.dictionary.attributes;
  const pages = [];
  const byOwner = new Map();
  const generic = new Map();
  for (const [name, value] of Object.entries(fields)) {
    const url = root + 'fields/' + segment(name) + '/';
    pages.push({ url, name, value, pointer: '/dictionary/attributes/' + pointerKey(name) });
    generic.set(name, { url, signature: JSON.stringify(value) });
  }
  for (const group of ['classes','objects']) {
    for (const [owner, { attributes }] of Object.entries(schema[group])) {
      const byField = new Map();
      for (const [name, value] of Object.entries(attributes)) {
        const supplied = generic.get(name);
        let url = supplied?.url;
        if (!supplied || supplied.signature !== JSON.stringify(value)) {
          url = root + 'owners/' + group + '/' + segment(owner) + '/fields/' + segment(name) + '/';
          pages.push({ url, name, value, owner: group + '/' + owner, pointer: '/' + group + '/' + pointerKey(owner) + '/attributes/' + pointerKey(name) });
        }
        byField.set(name, url);
      }
      byOwner.set(base + group + '/' + segment(owner) + '/', byField);
    }
  }
  return { root, pages, byOwner, generic, version, fieldsByUrl: new Map(pages.map(field => [field.url, field])) };
}

function annotation(value) {
  const note = value?.['@deprecated'];
  if (!note) return '';
  const replacement = Array.isArray(note.superseded_by)
    ? ' · ' + (note.superseded_by.length ? note.superseded_by.join(', ') : 'No successor') : '';
  return `<p><strong>Deprecated</strong> ${escape(note.since || '')} · ${escape(note.message || '')}${escape(replacement)}</p>`;
}

export function dictionaryFieldHtml(entry, d) {
  const value = entry.value;
  const rows = Object.entries(value.enum || {}).map(([code, item]) =>
    `<tr id="value-${escape(encodeURIComponent(code))}"><th scope="row">${escape(code)}</th><td>${escape(item.caption || '')}</td><td>${escape(description(item.description))}${annotation(item)}</td></tr>`).join('');
  return `<h1>${escape(entry.name)}</h1><p><a href="${escape(d.root)}">OCSF ${escape(d.version)} dictionary</a></p><p>${escape(value.caption || entry.name)} · <code>${escape(value.type || '')}</code></p><p>${escape(description(value.description))}</p>` +
    (entry.owner ? `<p>Owner <code>${escape(entry.owner)}</code></p>` : '') +
    `<dl>${[['Requirement', value.requirement], ['Cardinality', value.is_array ? 'Array' : 'Scalar'], ['Object type', value.object_type], ['Group', value.group], ['Profile', value.profile]]
      .filter(([,item]) => item != null).map(([label,item]) => `<dt>${label}</dt><dd>${escape(item)}</dd>`).join('')}</dl>` +
    annotation(value) + (rows ? `<table><caption>Enum values</caption><thead><tr><th scope="col">Value</th><th scope="col">Name</th><th scope="col">Description</th></tr></thead><tbody>${rows}</tbody></table>` : '') +
    `<p>Compiled source <code>${escape(entry.pointer)}</code></p>`;
}

export function dictionaryIndexHtml(d) {
  const groups = new Map();
  for (const [name, { url }] of [...d.generic].sort(([a],[b]) => a.localeCompare(b, 'en'))) {
    const initial = name[0].toUpperCase();
    if (!groups.has(initial)) groups.set(initial, []);
    groups.get(initial).push(`<li><a href="${escape(url)}">${escape(name)}</a></li>`);
  }
  return `<h1>OCSF ${escape(d.version)} dictionary</h1><nav aria-label="Attribute initials">${[...groups.keys()].map(c =>
    `<a href="#group-${encodeURIComponent(c)}">${escape(c)}</a>`).join(' ')}</nav>` +
    [...groups].map(([initial, fields]) => `<section><h2 id="group-${encodeURIComponent(initial)}">${escape(initial)}</h2><ul>${fields.join('')}</ul></section>`).join('');
}

export function activeDictionary(knowledgeRoot, receipt, base) {
  const version = receipt.summary?.ocsf_version;
  if (!officialReferences().has(version)) return;
  const source = fieldSource(version);
  if (!Object.hasOwn(receipt.files, source)) return;
  return loadOfficialDictionary(knowledgeRoot, version, base);
}

const loaded = new Map();
export function loadOfficialDictionary(knowledgeRoot, version, base) {
  const key = JSON.stringify([knowledgeRoot, version, base]);
  if (loaded.has(key)) return loaded.get(key);
  const result = dictionary(readPinnedSchema(join(knowledgeRoot, fieldSource(version)), version), version, base);
  loaded.set(key, result);
  return result;
}

export function readPinnedSchema(path, version) {
  const bytes = readFileSync(path);
  if (officialReferences().get(version) !== createHash('sha256').update(bytes).digest('hex')) {
    throw new Error('OCSF reference differs from the native release pin: ' + version);
  }
  return decodeReference(bytes);
}

export function enumDisclosure(name, definition, values, english = false) {
  const members = Object.entries(values || {});
  if (!members.length) return '';
  const items = members.map(([code, value]) => {
    const fragment = encodeURIComponent(code);
    const id = 'field-' + name + '-value-' + fragment;
    const ownerLink = '#' + encodeURIComponent(id);
    const definitionLink = definition + '#' + encodeURIComponent('value-' + fragment);
    return `<div id="${escape(id)}"><dt><a href="${escape(ownerLink)}">${escape(code)}</a> <a href="${escape(definitionLink)}">${escape(value.caption || code)}</a></dt><dd>${escape(description(value.description))}${annotation(value)}</dd></div>`;
  }).join('');
  const label = english ? 'Values' : 'Valeurs';
  const accessible = english ? 'Values for ' : 'Valeurs de ';
  return `<details data-field-enum><summary aria-label="${accessible}${escape(name)}">${label} (${members.length})</summary><dl>${items}</dl></details>`;
}

export function simplifyOwner(html, ownerUrl, fields, fieldsByUrl) {
  const details = [];
  // The native exporter writes a fixed five-column table for every class and
  // object. Preserve annotation links in the attribute cell and all source HTML.
  const table = html.replace(/<tr><td>([\w/]+)([^]*?)<\/td><td>([^]*?)<\/td><td>([^]*?)<\/td>/g,
    (original, name, annotation, type, mappings) => {
      const definition = fields.get(name);
      if (!definition) return original;
      const count = (mappings.match(/<a href="/g) || []).length;
      let display = mappings;
      if (count > 32) {
        const url = ownerUrl + 'mappings/' + segment(name) + '/';
        details.push({ url, name, html: `<h1>${escape(name)} · mapping paths</h1><p><a href="${escape(ownerUrl)}#field-${escape(name)}">OCSF attribute</a></p><p>${mappings}</p>` });
        display = `<a href="${escape(url)}">${count} chemins de correspondance</a>`;
      }
      const disclosure = enumDisclosure(name, definition, fieldsByUrl?.get(definition)?.value.enum);
      return `<tr id="field-${escape(name)}"><td><a href="${escape(definition)}">${escape(name)}</a>${annotation}</td><td>${type}${disclosure}</td><td>${display}</td>`;
    });
  return { html: table, details };
}
