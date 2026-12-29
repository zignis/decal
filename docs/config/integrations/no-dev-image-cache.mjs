// @ts-check

// stop browser from caching images on dev server
/** @type {import('astro').AstroIntegration} */
export const noDevImageCache = {
	name: 'no-dev-image-cache',
	hooks: {
		'astro:server:setup': ({ server }) => {
			server.middlewares.use((req, res, next) => {
				if (req.url?.startsWith('/_image')) {
					const setHeader = res.setHeader.bind(res);
					res.setHeader = (name, value) =>
						setHeader(name, name.toLowerCase() === 'cache-control' ? 'no-store' : value);
				}
				next();
			});
		},
	},
};
