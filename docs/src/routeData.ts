import { defineRouteMiddleware } from '@astrojs/starlight/route-data';

export const onRequest = defineRouteMiddleware(({ locals }) => {
	const { id, toc } = locals.starlightRoute;
	if (!id.startsWith('examples/') || !toc) return;
	toc.items.push(
		{ depth: 2, slug: 'run-it', text: 'Run it', children: [] },
		{ depth: 2, slug: 'source', text: 'Source', children: [] }
	);
});
