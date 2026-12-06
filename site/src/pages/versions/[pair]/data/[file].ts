import type { APIRoute } from 'astro';
import { comparison } from '../../../../../scripts/version-comparison.mjs';

export function getStaticPaths() {
  const { pair, files } = comparison();
  return [...files].map(([file, raw]) => ({ params: { pair, file }, props: { raw } }));
}

export const GET: APIRoute = ({ props }) =>
  new Response(props.raw, { headers: { 'Content-Type': 'application/json; charset=utf-8' } });
