export const scrollableTables = {
	name: 'scrollable-tables',
	element: [
		{
			filter: ['table'],
			visit: (table, context) =>
				context.wrapNode(table, {
					type: 'element',
					tagName: 'div',
					properties: { className: ['table'] },
					children: [],
				}),
		},
	],
};
