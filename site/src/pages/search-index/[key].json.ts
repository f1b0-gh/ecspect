import type { APIRoute } from 'astro';
import { presentation } from '../../../scripts/presentation.mjs';

export async function getStaticPaths() {
  const { indexes } = await presentation(import.meta.env.BASE_URL);
  return indexes.map(({ key, payload }) => ({ params: { key }, props: { payload } }));
}

export const GET: APIRoute = ({ props }) =>
  new Response(props.payload, { headers: { 'Content-Type': 'application/json; charset=utf-8' } });
