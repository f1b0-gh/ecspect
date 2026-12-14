import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { description, escape } from './schema-dictionary.mjs';
import { browserRoot, link } from './schema-browser-navigation.mjs';

export function readSdkRecipes(file, files) {
  const bytes = readFileSync(file);
  if (createHash('sha256').update(bytes).digest('hex') !== files['observables.md']) {
    throw new Error('SDK observable inventory differs from the native export receipt');
  }
  const expected = new Set(Object.keys(files).filter(path => /^observables\/[^/]+\.md$/.test(path)));
  const composites = [];
  const counts = { Simple:0, Composite:0, 'Spécialisation d’algorithme':0 };
  for (const line of bytes.toString('utf8').split('\n')) {
    if (!line.startsWith('| [')) continue;
    const row = /^\| \[([^\]]+)\]\((observables\/[A-Za-z0-9][\w.-]*\.md)\) \| ([^|]+?) \|/.exec(line);
    if (!row || !expected.delete(row[2]) || !Object.hasOwn(counts,row[3])) {
      throw new Error('Invalid recipe in the native SDK observable inventory');
    }
    counts[row[3]]++;
    if (row[3] === 'Composite') composites.push({name:row[1], path:row[2].slice(0,-3) + '/'});
  }
  if (expected.size) throw new Error('Native SDK observable inventory is missing a receipted recipe');
  // Lead with the common network endpoint example. Preserve native order for the remaining recipes.
  const endpoint = composites.findIndex(recipe => recipe.path === 'observables/ip-port/');
  if (endpoint > 0) composites.unshift(...composites.splice(endpoint,1));
  return {composites, simple:counts.Simple, specializations:counts['Spécialisation d’algorithme']};
}

function types(schema) {
  return schema.objects.observable?.attributes?.type_id?.enum || {};
}

function typePath(code, value) {
  const name = (value.caption || '').toLowerCase().replace(/[^a-z0-9]+/g,'-').replace(/^-|-$/g,'');
  return 'observables/' + encodeURIComponent(code) + (name ? '-' + name : '') + '/';
}

function recipesSection(base, active, recipes) {
  const all = link(base + 'observables/', 'ECSpect SDK extraction recipes');
  if (!recipes?.composites.length) return '<p>' + all + ' for OCSF ' + escape(active) + '.</p>';
  const items = recipes.composites.map(recipe => '<li>' + link(base + recipe.path,recipe.name) + '</li>');
  return '<section id="composite-observables"><h2>Composite observables</h2><p>The active ECSpect SDK catalogue for OCSF ' +
    escape(active) + ' contains ' + recipes.composites.length + ' composite, ' + recipes.simple + ' simple and ' +
    recipes.specializations + ' specialization recipes. A composite combines component observables from the same occurrence.</p>' +
    '<ul class="schema-list">' + items.join('') + '</ul><p>' + all + '</p></section>';
}

export function addObservablePages({base, version, schemas, active, observables, recipes, nativeFiles, add, switcher}) {
  const root = browserRoot(base,version);
  const versions = [...schemas.keys()];
  const values = types(schemas.get(version));
  const index = root + 'observables/';
  const composite = recipes?.composites.length > 0;
  let body = '<h1>Observables</h1><p>Browse the observable types defined by OCSF ' + escape(version) + '.</p>';
  if (composite) body += '<nav aria-label="Observable groups">' + link('#composite-observables','Composite observables') +
    ' · ' + link('#ocsf-observable-types','OCSF observable types') + '</nav>';
  if (observables) body += recipesSection(base,active,recipes);
  body += '<section id="ocsf-observable-types"><h2>OCSF observable types</h2><table><thead><tr><th>Type ID</th><th>Observable</th></tr></thead><tbody>';
  for (const [code,value] of Object.entries(values)) {
    const name = value.caption || code;
    const path = typePath(code,value);
    body += '<tr><td>' + escape(code) + '</td><th scope="row">' + link(root + path,name) + '</th></tr>';
    const source = root + 'objects/observable/#field-type_id-value-' + encodeURIComponent(encodeURIComponent(code));
    let detail = '<p class="crumb">' + link(index,'Observables') + '</p><h1>' + escape(name) + '</h1><p>OCSF ' +
      escape(version) + ' · Type ID ' + escape(code) + '</p><p>' + escape(description(value.description)) +
      '</p><p>' + link(source,'OCSF source definition') + '</p>';
    if (version === active && Object.hasOwn(nativeFiles,'ocsf-observables/' + code + '.md')) {
      detail += '<p>' + link(base + 'ocsf-observables/' + encodeURIComponent(code) + '/','Native mapping evidence for this type') + '</p>';
    }
    if (composite) detail += '<p>' + link(index + '#composite-observables','Browse SDK composite observables') + '</p>';
    const choice = switcher(version,versions,other => {
      const match = types(schemas.get(other))[code];
      return browserRoot(base,other) + (match ? typePath(code,match) : 'observables/');
    });
    add('versions/' + version + '/' + path,name + ' · OCSF ' + version,version,detail,choice);
  }
  body += '</tbody></table></section>';
  add('versions/' + version + '/observables/','Observables · OCSF ' + version,version,body,
    switcher(version,versions,v => browserRoot(base,v) + 'observables/'));
}
