const input = document.getElementById('filter');
const status = document.getElementById('filter-status');
let rows;

function filterRows() {
  const term = input.value.trim().toLocaleLowerCase();
  if (!rows && !term) return;
  rows ??= Array.from(document.querySelectorAll('article tbody tr, article ul > li'), element => ({
    element,
    text: (element.textContent || '').toLocaleLowerCase(),
  }));
  let visible = 0;
  for (const { element, text } of rows) {
    const hidden = !text.includes(term);
    if (element.hidden !== hidden) element.hidden = hidden;
    if (!hidden) visible++;
  }
  if (!term) status.textContent = '';
  else if (document.documentElement.lang === 'en') {
    status.textContent = `${visible} ${visible === 1 ? 'result' : 'results'} of ${rows.length}`;
  } else {
    status.textContent = `${visible} résultat(s) sur ${rows.length}`;
  }
}

input.addEventListener('input', filterRows);
const field = new URLSearchParams(location.search).get('field');
if (field && location.pathname.endsWith('/targets/')) {
  input.value = field;
  filterRows();
}
