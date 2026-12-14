import type { APIRoute } from 'astro';
import { comparisons } from '../../../../../scripts/version-comparison.mjs';

export function getStaticPaths() {
  return comparisons().flatMap(({pair, files}) => [...files].map(([file, raw]) => ({params:{pair,file},props:{raw}})));
}

export const GET: APIRoute = ({ props }) =>
  new Response(props.raw, { headers: { 'Content-Type': 'application/json; charset=utf-8' } });
