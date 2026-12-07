import type { APIRoute } from 'astro';
import { deprecations } from '../../../scripts/deprecations.mjs';
export const GET: APIRoute = () => new Response(deprecations().raw, {headers:{'Content-Type':'application/json; charset=utf-8'}});
