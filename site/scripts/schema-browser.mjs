import { readFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { createHash } from 'node:crypto';
import { comparisons, sectionNames } from './version-comparison.mjs';
import { addObservablePages, readSdkRecipes } from './schema-browser-observables.mjs';
import { ownerRows, ownerList } from './schema-owner-list.mjs';
import { mappingScope } from './schema-mapping-scope.mjs';
import { deprecationRoot } from './deprecations.mjs';
import { dictionary, description, enumDisclosure, escape, fieldSource, officialReferences, readPinnedSchema } from './schema-dictionary.mjs';
import { browserFooter, browserHeader, browserRoot, link } from './schema-browser-navigation.mjs';

const css = readFileSync('src/schema-browser.css', 'utf8');
export const browserCss = '_astro/schema-browser-' + createHash('sha256').update(css).digest('hex').slice(0,12) + '.css';
const filter = readFileSync('src/scripts/page-filter.mjs', 'utf8');
const filterAsset = '_astro/schema-field-filter-' + createHash('sha256').update(filter).digest('hex').slice(0,12) + '.mjs';
const sections = { classes:'Classes', objects:'Objects', profiles:'Profiles' };
const kind = { classes:'Class', objects:'Object', profiles:'Profile' };
const segment = name => name.split('/').map(encodeURIComponent).join('/');
const number = n => n.toLocaleString('en-US');
const pathFor = (version, section = '', name = '') => 'versions/' + version + '/' + (section && section + '/') + (name && segment(name) + '/');
const caption = record => record.caption || record.name;
const list = rows => '<ul class="schema-list">' + rows.map(row => '<li>' + row + '</li>').join('') + '</ul>';

function switcher(current, versions, hrefFor) {
  return '<nav class="release-switch" aria-label="Schema release"><span>Release</span>' +
    versions.map(version => version === current ? `<strong aria-current="true">${escape(version)}</strong>` : link(hrefFor(version),version)).join('') + '</nav>';
}

function diffSummary(base, report) {
  const {manifest, pair, bySection} = report;
  const prefix = base + 'versions/' + pair + '/';
  const schemaCount = bySection.reduce((sum,s) => sum + s.info.kinds.schema,0);
  const editorialCount = manifest.total - schemaCount;
  const examples = [];
  for (const section of bySection.filter(s => ['classes','objects','profiles'].includes(s.key))) {
    const added = section.changes.filter(c => c.op === 'add' && c.path.split('/').length === 3);
    if (!added.length) continue;
    const label = c => link(prefix + section.key + '/changes/' + c.id + '/', c.after.caption || c.path.split('/').at(-1));
    examples.push(`<li>${kind[section.key]} additions (${added.length}) include ${added.slice(0,3).map(label).join(', ')}.</li>`);
  }
  const requirements = bySection.find(s => s.key === 'classes')?.changes || [];
  const changed = requirements.find(c => c.op === 'replace' && c.path.endsWith('/requirement'));
  if (changed) {
    const [, , owner, , field] = changed.path.split('/');
    const label = link(prefix + 'classes/changes/' + changed.id + '/',owner + '.' + field);
    examples.push('<li>' + label + ' changed from ' + escape(changed.before) + ' to ' + escape(changed.after) + '.</li>');
  }
  const removed = bySection.flatMap(s => s.changes.filter(c => c.op === 'remove').map(c => ({s,c})));
  if (removed.length && removed.every(({c}) => c.path.endsWith('/source'))) {
    examples.push('<li>The ' + removed.length + ' removals are source URLs on attributes of ' +
      removed.map(({s,c}) => link(prefix + s.key + '/changes/' + c.id + '/',c.path.split('/')[2])).join(' and ') + '. Both objects remain in the schema.</li>');
  }
  return `<h2>What changed from ${escape(manifest.from_version)} to ${escape(manifest.to_version)}?</h2>
<p>${number(manifest.total)} changes to individual schema properties. ${number(schemaCount)} change definitions or constraints and ${number(editorialCount)} revise wording.</p>
<ul>${examples.join('')}</ul><p>${link(prefix,'Compare OCSF ' + manifest.from_version + ' → ' + manifest.to_version)} · ${link(deprecationRoot(base,manifest.to_version),'OCSF ' + manifest.to_version + ' deprecations')}</p>`;
}

function compareFromHome(base, report) {
  const {manifest,bySection} = report;
  const addedClass = bySection.find(s => s.key === 'classes')?.changes.find(c => c.op === 'add' && c.path.split('/').length === 3);
  const example = addedClass ? ' The new ' + link(base + pathFor(manifest.to_version,'classes',addedClass.path.split('/')[2]),addedClass.after.caption) + ' class is one example.' : '';
  return '<p>' + link(base + 'versions/','What changed from ' + manifest.from_version + ' to ' + manifest.to_version + '?') +
    ' The comparison covers ' + number(manifest.total) + ' changes.' + example + '</p>';
}

function ownerContent({base, version, section, name, record, fields, sources, reports, active, nativeFiles, scope}) {
  const parent = base + pathFor(version,section);
  const owner = base + section + '/' + segment(name) + '/';
  const excluded = scope?.owners[section + '/' + name];
  const unsupportedClass = section === 'classes' && excluded !== undefined;
  let html = `<p class="crumb">${link(parent,sections[section])} / ${escape(name)}</p><h1>${escape(caption(record))}</h1>`;
  if (!unsupportedClass) html += `\n<p>${escape(description(record.description))}</p>`;
  if (excluded !== undefined) {
    const reason = section === 'classes'
      ? 'This event class belongs to OCSF Unmanned Systems. ECSpect excludes this category from its ECS mappings.'
      : 'This object is used only by OCSF Unmanned Systems classes. The ECSpect aviation exclusion covers its ECS mappings.';
    const decision = 'https://github.com/f1b0-gh/ecspect/blob/' + scope.nativeCommit + '/knowledge/ocsf-scope.okf.md';
    const status = unsupportedClass ? 'Unsupported by ECSpect' : 'Outside ECSpect mapping scope';
    html += `<aside data-mapping-exclusion aria-label="ECS mapping scope"><strong>${status}</strong><p>${reason} You can browse all ${excluded} attributes from OCSF ${escape(version)} below.</p>${link(decision,'Mapping scope decision')}</aside>`;
  }
  const note = record['@deprecated'];
  if (note) {
    const successors = (note.superseded_by || []).map(next => sources[section][next] ? link(parent + segment(next) + '/',next) : escape(next));
    html += `<aside><strong>Deprecated${note.since ? ' since ' + escape(note.since) : ''}</strong><p>${escape(description(note.message))}</p>${successors.length ? '<p>Successor ' + successors.join(', ') + '</p>' : ''}</aside>`;
  }
  if (record.uid != null || record.category_name) html += '<p>' + [record.category_name,record.uid != null && kind[section] + ' UID ' + record.uid].filter(Boolean).map(escape).join(' · ') + '</p>';
  const profiles = (record.profiles || []).filter(key => sources.profiles[key]);
  if (profiles.length) html += '<p>Profiles · ' + profiles.map(key => link(base + pathFor(version,'profiles',key),caption(sources.profiles[key]))).join(', ') + '</p>';
  const entries = Object.entries(record.attributes || {});
  if (entries.length) {
    const urls = fields.byOwner.get(owner);
    html += `<h2>Attributes</h2><div class="field-filter"><label for="filter">Find an attribute</label><input id="filter" type="search" autocomplete="off"><span id="filter-status" aria-live="polite"></span></div><script type="module" src="${escape(base + filterAsset)}"></script><table><thead><tr><th>Attribute</th><th>Type</th><th>Requirement</th></tr></thead><tbody>`;
    for (const [field, value] of entries) {
      const fieldUrl = urls.get(field);
      const type = value.object_type && sources.objects[value.object_type] ? link(base + pathFor(version,'objects',value.object_type),value.object_type) : escape(value.type || '');
      const values = enumDisclosure(field,fieldUrl,value.enum,true);
      html += `<tr id="field-${escape(field)}"><td>${link(fieldUrl,field)}${value['@deprecated'] ? ' <small>Deprecated</small>' : ''}</td><td>${type}${value.is_array ? ' (array)' : ''}${values}</td><td>${escape(value.requirement || '—')}</td></tr>`;
    }
    html += '</tbody></table>';
  }
  if (section === 'profiles') {
    for (const group of ['classes','objects']) {
      const matches = Object.entries(sources[group]).filter(([,item]) => item.profiles?.includes(name));
      if (matches.length) html += '<h2>' + sections[group] + ' using this profile</h2>' + list(matches.map(([key,item]) => link(base + pathFor(version,group,key),caption(item))));
    }
  }
  const pointer = '/' + section + '/' + name.replaceAll('~','~0').replaceAll('/','~1');
  for (const report of reports) {
    const change = report.bySection.find(s => s.key === section)?.groups.find(g => g.pointer === pointer);
    if (!change) continue;
    const url = base + 'versions/' + report.pair + '/' + section + '/definitions/' + change.id + '/';
    const added = change.changes.some(c => c.path === pointer && c.op === 'add');
    const label = added ? `Added in OCSF ${report.manifest.to_version}` :
      `Changes from ${report.manifest.from_version} to ${report.manifest.to_version} (${change.changes.length})`;
    html += '<p>' + link(url,label) + '</p>';
  }
  const mappedCount = scope?.mapped[section + '/' + name];
  if (section !== 'profiles' && excluded === undefined) {
    html += mappedCount ? '<p>' + mappedCount + ' OCSF ' + (mappedCount === 1 ? 'attribute has' : 'attributes have') + ' recorded ECSpect field mappings.</p>' :
      '<p><strong>No ECS field mapping</strong> in the published ECSpect crosswalk for OCSF ' + escape(version) + '.</p>';
  }
  if (mappedCount && active === version && section !== 'profiles' && Object.hasOwn(nativeFiles,section + '/' + name + '.md')) html += '<p>' + link(owner,'View ECS field mappings for ' + caption(record)) + '</p>';
  return html;
}

function purpose(base, mapping) {
  const proof = mapping ? ' ' + link(base + 'how-it-works/#authentication-source-ip', 'Inspect the Authentication mapping') + '.' : '';
  return '<p>Does your data source deliver the fields and relationships a detection needs? ECSpect defines those requirements as data contracts. Its SDK checks actual events against the contracts.</p>' +
    '<p>For a detection that reads <code>source.ip</code>, an OCSF Authentication event can supply the address at <code>src_endpoint.ip</code>. ECSpect records this correspondence for teams normalizing OCSF events into ECS-shaped fields. The mapping verifies both paths. Check the values and their meaning before using them in a detection.' + proof + '</p>';
}

function exportGuide(base, nativeFiles, mapping) {
  return `<h1>How ECSpect works</h1>
${purpose(base,null)}
${mapping ? `<section id="authentication-source-ip"><h2>Authentication source IP</h2>
<p>The audited row connects <code>class:authentication.src_endpoint.ip</code> in OCSF to <code>source.ip</code> in ECS. The audit verified that both paths exist. It did not establish that the address identifies the same participant in every event. Check which endpoint the producer recorded before using the field in a detection.</p>
<p>The original record identifies the snapshot and lists the mapping conditions, diagnostics and provenance. ${link(base + mapping, 'Read the original correspondence record (French)')}.</p></section>` : ''}
<p>A verified structural correspondence establishes that the paths exist. Teams still need to check the meaning of the values and the rest of the event before using a detection. ECSpect also defines extensions, so an ECS-shaped output can include fields outside standard ECS.</p>
<h2>From an event to a field</h2><p>OCSF organizes events into classes such as Authentication. Classes reuse objects and give attributes a meaning in context. ECS organizes fields into groups such as <code>source</code> and <code>user</code>. ECSpect connects the two so you can look up an OCSF attribute, follow its ECS mapping, and inspect the evidence for that mapping.</p>
<p>The ${link('https://schema.ocsf.io/','upstream OCSF schema browser')} describes OCSF releases. Its dictionary defines shared attributes. Select a class or object here to see its own requirements and enum values. ECSpect also records field correspondences and observable extraction recipes.</p>
<h2>Why the definitions use Nickel</h2><p>A class can reuse an object, and many datasets can share one profile. Nickel lets maintainers define those pieces once, compose them, and check contracts when evaluating the catalogue. The website and SDK use the same definitions. You can browse the entire schema without learning Nickel.</p>
<h2>Export YAML or JSON Schema</h2><p>From a checkout with the <code>ecspect</code> CLI installed, export an evaluated Nickel module as YAML. Add a member name to export just that part.</p>
<pre><code>ecspect export-yaml catalogue/release/ocsf_1_10_0.ncl ocsf &gt; ocsf.yaml</code></pre>
<p>JSON Schema describes one selected event, state, or record. Save this selection as <code>selection.json</code> and export its structural constraints. The native validator handles relationships between fields.</p>
<pre><code>{"kind":"event","definition":"events/endpoint/process","activity":"create","profiles":[]}</code></pre>
<pre><code>ecspect export-json-schema . selection.json &gt; process.schema.json</code></pre>
<p>${[['sources','Browse the source files'],['correspondences','Browse the mappings']].filter(([key]) => Object.hasOwn(nativeFiles,key + '.md')).map(([key,title]) => link(base + key + '/',title)).join(' · ')}</p>`;
}

export function browserInputs(receipt, observableIndex) {
  const available = [];
  for (const [version,pin] of officialReferences()) {
    const name = fieldSource(version);
    if (!Object.hasOwn(receipt.files,name)) continue;
    if (receipt.files[name] !== pin) throw new Error('Export declares different OCSF reference bytes for ' + version);
    available.push(version);
  }
  return {available, active:receipt.summary.ocsf_version, nativeFiles:receipt.files,
    observables:Object.hasOwn(receipt.files,'observables.md'),
    recipes:observableIndex && Object.hasOwn(receipt.files,'observables.md') ? readSdkRecipes(observableIndex,receipt.files) : undefined};
}

export function buildBrowser({base, referenceRoot, active, observables, recipes, available = [...officialReferences().keys()], csvRelease, nativeFiles = {}}) {
  const reports = comparisons().filter(r => available.includes(r.manifest.from_version) && available.includes(r.manifest.to_version));
  const versions = [...available].reverse();
  if (!versions.length || !base.startsWith('/') || !base.endsWith('/')) throw new Error('Missing published releases or invalid site base');
  const latest = versions[0];
  const scopes = mappingScope();
  const example = scopes.get(active)?.exampleRow;
  const matches = example == null ? [] : Object.keys(nativeFiles).filter(name => /^correspondences\/[a-f0-9]{64}\/rows\/\d+\.md$/.test(name) && name.endsWith('/' + example + '.md'));
  if (matches.length > 1) throw new Error('Ambiguous native Authentication mapping');
  const mapping = matches.length ? matches[0].slice(0,-3) + '/' : null;
  const schemas = new Map(versions.map(v => [v,readPinnedSchema(join(referenceRoot, v + '.ncl'),v)]));
  const headers = Object.fromEntries(versions.map(v => [v,browserHeader(base,v)]));
  let footer = browserFooter(base);
  if (csvRelease) footer += ' · ' + link(csvRelease,'CSV downloads');
  const pages = new Map();
  function add(path,title,version,body,choice='', redirect='') {
    const canonical = escape(redirect || base + (path || pathFor(latest)));
    const refresh = redirect ? `<meta http-equiv="refresh" content="0;url=${canonical}">` : '';
    pages.set(path + 'index.html', `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta name="description" content="${escape(title)}. Browse ECSpect field mappings and the upstream OCSF reference by release."><link rel="canonical" href="${canonical}">${refresh}<link rel="icon" href="data:,"><title>${escape(title)} · ECSpect</title><link rel="stylesheet" href="${escape(base + browserCss)}"></head><body class="schema-browser"><a class="skip" href="#content">Skip to content</a>${headers[version]}<main id="content">${choice}<article>${body}</article></main><footer>${footer}</footer></body></html>`);
  }
  for (const [version,schema] of schemas) {
    const root = browserRoot(base,version);
    const scope = scopes.get(version);
    if (!scope) throw new Error('Missing published ECSpect mapping coverage for OCSF ' + version);
    const rows = Object.fromEntries(Object.keys(sections).map(section => [section,ownerRows(section,schema[section],scope)]));
    for (const [owner,count] of Object.entries(scope.mapped)) {
      const slash = owner.indexOf('/');
      const definition = schema[owner.slice(0,slash)]?.[owner.slice(slash + 1)];
      if (!definition || count > Object.keys(definition.attributes).length) throw new Error('Mapped attributes disagree for ' + owner);
    }
    const listing = section => ownerList(section,rows[section],name => base + pathFor(version,section,name));
    for (const [owner,count] of Object.entries(scope?.owners || {})) {
      const slash = owner.indexOf('/');
      const definition = schema[owner.slice(0,slash)]?.[owner.slice(slash + 1)];
      if (!definition || count !== Object.keys(definition.attributes).length) {
        throw new Error('Excluded attribute count disagrees for OCSF ' + version + ' ' + owner);
      }
    }
    const fields = dictionary(schema,version,base);
    const related = reports.filter(r => [r.manifest.from_version,r.manifest.to_version].includes(version));
    const choice = switcher(version,versions,v => base + pathFor(v));
    const overview = `<h1>ECSpect catalogue</h1><p>Compatible with OCSF ${escape(version)}</p>${purpose(base,mapping)}
<nav class="schema-sections" aria-label="Browse this release">${Object.entries(sections).map(([key,title]) => link(root + key + '/', (key === 'profiles' ? 'OCSF profiles' : title) + ' (' + rows[key].filter(row => !row.deprecated && !row.unsupported).length + ')')).join('')}${link(deprecationRoot(base,version),'Deprecations')}</nav>
${related.length ? compareFromHome(base,related.at(-1)) : ''}<h2>ECSpect classes by category</h2><p>Browse ECS field mappings for OCSF event classes.</p>${listing('classes')}`;
    const objects = root + 'objects/';
    add(pathFor(version,'dictionary'), 'Browse objects in OCSF ' + version, version,
      '<h1>Browse objects</h1><p>' + link(objects, 'Open objects in OCSF ' + version) + '</p>', '', objects);
    addObservablePages({base,version,schemas,active,observables,recipes,nativeFiles,add,switcher});
    add(pathFor(version),'ECSpect catalogue · OCSF ' + version,version,overview,choice);
    if (version === latest) add('','ECSpect catalogue · OCSF ' + version,version,overview,choice);
    for (const [section,title] of Object.entries(sections)) {
      const sectionChoice = switcher(version,versions,v => base + pathFor(v,section));
      const heading = section === 'profiles' ? 'OCSF profiles' : 'ECSpect ' + section;
      const intro = section === 'profiles' ? 'Profiles defined by OCSF ' + version + '.' :
        'Compatible with OCSF ' + version + '. Explore ECS field mappings for ' + (section === 'classes' ? 'event classes' : 'reusable objects') + '. Counts show OCSF attributes with at least one recorded ECSpect mapping.';
      add(pathFor(version,section),heading + ' · OCSF ' + version,version,`<h1>${heading}</h1><p>${intro}</p>` + listing(section),sectionChoice);
      for (const [name,record] of Object.entries(schema[section])) {
        const ownerChoice = switcher(version,versions,v => base + pathFor(v,section,schemas.get(v)[section][name] ? name : ''));
        const body = ownerContent({base,version,section,name,record,fields,sources:schema,reports:related,active,nativeFiles,scope});
        add(pathFor(version,section,name),caption(record) + ' · OCSF ' + version,version,body,ownerChoice);
      }
    }
  }
  if (reports.length) {
    let body = '<h1>Compare OCSF releases</h1>';
    for (const r of [...reports].reverse()) {
      body += diffSummary(base,r) + '<p>An addition introduces a property. A replacement changes its value. A removal drops the property at the linked path. A deprecated definition remains available and can name a successor.</p>';
      body += '<table><thead><tr><th>Section</th><th>Added</th><th>Removed</th><th>Replaced</th></tr></thead><tbody>' + r.bySection.map(s =>
        '<tr><th>' + link(base + 'versions/' + r.pair + '/' + s.key + '/',sectionNames[s.key]) + '</th><td>' + s.info.ops.add + '</td><td>' + s.info.ops.remove + '</td><td>' + s.info.ops.replace + '</td></tr>').join('') + '</tbody></table>';
    }
    body += '<h2>Browse a release</h2>' + list(versions.map(v => link(base + pathFor(v),'OCSF ' + v) + ' · ' + link(deprecationRoot(base,v),'Deprecated definitions in ' + v)));
    add('versions/','Compare OCSF releases',latest,body);
  }
  add('how-it-works/','How ECSpect works',latest,exportGuide(base,nativeFiles,mapping));
  return {pages,navigation:{base,latest,headers,footerLinks:footer,retiredAttributeIndexes:versions}};
}

export function writeBrowser(output, options, overlay = false) {
  const {pages, navigation} = buildBrowser(options);
  for (const [path,html] of [...pages, [browserCss,css], [filterAsset,filter]]) {
    const file = join(output,path);
    mkdirSync(dirname(file),{recursive:true});
    writeFileSync(file,html);
  }
  if (overlay) writeFileSync(join(output,'browser-nav.json'),JSON.stringify(navigation));
  return pages.size;
}
