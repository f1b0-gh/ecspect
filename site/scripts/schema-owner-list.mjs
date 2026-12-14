import { escape } from './schema-dictionary.mjs';
import { link } from './schema-browser-navigation.mjs';

const states = [
  {name:'current', deprecated:false, unsupported:false},
  {name:'deprecated', deprecated:true, unsupported:false},
  {name:'unsupported', deprecated:false, unsupported:true},
  {name:'all', deprecated:true, unsupported:true},
];

function visible(row, state) {
  return (!row.deprecated || state.deprecated) && (!row.unsupported || state.unsupported);
}

function visibility(rows) {
  return 'data-visible-in="' + states.filter(state => rows.some(row => visible(row,state))).map(state => state.name).join(' ') + '"';
}

export function ownerRows(section, records, scope) {
  return Object.entries(records).map(([name,record]) => {
    const key = section + '/' + name;
    const mapped = scope.mapped[key] || 0;
    const status = section === 'profiles' || mapped ? '' :
      Object.hasOwn(scope.owners,key) ? 'Unsupported by ECSpect' : 'No ECS field mapping';
    return {name,record,mapped,status,unsupported:Boolean(status),deprecated:Boolean(record['@deprecated'])};
  });
}

export function ownerList(section, rows, url) {
  const hasDeprecated = rows.some(row => row.deprecated);
  const hasUnsupported = rows.some(row => row.unsupported);
  const controls = [];
  if (hasDeprecated) controls.push('<label><input id="show-deprecated" type="checkbox"> Show deprecated</label>');
  if (hasUnsupported) controls.push('<label><input id="show-unsupported" type="checkbox"> Show unsupported (OCSF only)</label>');
  const filters = controls.length ? '<fieldset><legend>Include in the list</legend>' + controls.join(' ') + '</fieldset>' : '';
  const count = states.map(state => '<span data-visible-in="' + state.name + '">Showing ' +
    rows.filter(row => visible(row,state)).length + ' of ' + rows.length + ' OCSF ' + section + '.</span>').join('');
  const groups = Map.groupBy([...rows].sort((a,b) => a.record.caption.localeCompare(b.record.caption,'en')), row =>
    section === 'classes' ? row.record.category_name || 'Other classes' : row.record.caption[0].toUpperCase());
  const sections = [...groups].sort(([a],[b]) => a.localeCompare(b,'en')).map(([group,members]) => {
    const categoryStatus = section === 'classes' && members.every(row => row.status === 'Unsupported by ECSpect') ? ' <small>Unsupported by ECSpect</small>' : '';
    const items = members.map(row => {
      const badges = (row.status ? ' <small>' + row.status + '</small>' : '') + (row.deprecated ? ' <small>Deprecated</small>' : '');
      const signal = row.mapped ? ' <small class="mapped-attributes">' + row.mapped + ' mapped ' + (row.mapped === 1 ? 'attribute' : 'attributes') + '</small>' : '';
      return '<li ' + visibility([row]) + '>' + link(url(row.name), row.record.caption) + badges + signal + '</li>';
    });
    return '<section class="owner-group" ' + visibility(members) + '><h3>' + escape(group) + categoryStatus +
      '</h3><ul class="schema-list">' + items.join('') + '</ul></section>';
  });
  return '<div class="scope-list">' + filters + '<p aria-live="polite">' + count + '</p>' + sections.join('') + '</div>';
}
