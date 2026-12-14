import { parseArgs } from 'node:util';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { browserInputs, writeBrowser } from './schema-browser.mjs';

const {values} = parseArgs({options:{
  output:{type:'string'}, base:{type:'string',default:'/'}, 'native-receipt':{type:'string'}, 'observable-index':{type:'string'},
  'reference-root':{type:'string',default:'../reference/ocsf'}, 'csv-release':{type:'string'},
}});
if (!values.output || !values['native-receipt']) throw new Error('Supply --output DIR and --native-receipt EXPORT/export.json');
const output = resolve(values.output);
if (existsSync(output) && readdirSync(output).length) throw new Error('Choose a new or empty output directory');
const receipt = JSON.parse(readFileSync(values['native-receipt'],'utf8'));
const inputs = browserInputs(receipt,values['observable-index'] || join(dirname(values['native-receipt']),'knowledge','observables.md'));
if (!inputs.available.length) throw new Error('The native export has no registered OCSF reference');
const count = writeBrowser(output,{
  ...inputs, base:values.base, referenceRoot:values['reference-root'], csvRelease:values['csv-release'],
},true);
console.log(count + ' schema browser pages written');
