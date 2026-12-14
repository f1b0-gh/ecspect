import type { APIRoute } from 'astro';
import { presentation } from '../../../scripts/presentation.mjs';

export async function getStaticPaths() {
  const { indexes } = await presentation(import.meta.env.BASE_URL);
  return indexes.flatMap(({ key, payload }) => [
    { params: { file: `${key}.json` }, props: { payload } },
    { params: { file: `${key}.json.gz` }, props: { payload } },
  ]);
}

export const GET: APIRoute = ({ params, props }) => {
  if (params.file?.endsWith('.gz')) {
    const gzip = new Blob([props.payload]).stream().pipeThrough(new CompressionStream('gzip'));
    return new Response(gzip, {
      headers: { 'Content-Type': 'application/gzip' },
    });
  }
  return new Response(props.payload, { headers: { 'Content-Type': 'application/json; charset=utf-8' } });
};
