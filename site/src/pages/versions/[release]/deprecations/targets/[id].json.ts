import type { APIRoute } from 'astro';
import { deprecations } from '../../../../../../scripts/deprecations.mjs';
export function getStaticPaths() {
  return deprecations().releases.flatMap(release => [...release.targets.values()].map(target => ({
    params:{release:'ocsf-' + release.version,id:target.id},props:{version:release.version,pointer:target.pointer},
  })));
}
export const GET: APIRoute = ({props}) => {
  const target = deprecations().release(props.version).targets.get(props.pointer);
  if (!target) throw new Error('Missing compiled deprecation target: ' + props.pointer);
  return new Response(JSON.stringify(target.value),{headers:{'Content-Type':'application/json; charset=utf-8'}});
};
