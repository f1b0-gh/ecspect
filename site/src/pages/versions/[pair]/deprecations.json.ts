import type {APIRoute} from 'astro';
import {deprecations} from '../../../../scripts/deprecations.mjs';

export function getStaticPaths() {
  return deprecations().reports.map(({pair,raw}) => ({params:{pair},props:{raw}}));
}
export const GET: APIRoute = ({props}) => new Response(props.raw, {headers:{'Content-Type':'application/json; charset=utf-8'}});
