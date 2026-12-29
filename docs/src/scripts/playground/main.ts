import './actions';
import { createEditor } from './editor';
import { defaultCode, setExample, showExample } from './examples';
import { form, restoreForm } from './form';
import { reload, update } from './preview';
import { readState, storeState } from './state';
import { showUploads } from './upload-list';
import { restoreUploads } from './uploads';

/** ms between an edit and the render */
const RENDER_DELAY = 150;

let delay: number | undefined;

// blocked by browser
await restoreUploads().catch(console.warn);
showUploads();

const state = await readState();
if (state) restoreForm(state.options);
setExample(state?.example);

createEditor(state?.code ?? defaultCode(), () => {
	showExample();
	storeState();
	clearTimeout(delay);
	delay = window.setTimeout(update, RENDER_DELAY);
});

form.addEventListener('change', ({ target }) => {
	storeState();
	if (target === form.default_family) reload();
	else update();
});

// a link was opened in the same tab
addEventListener('hashchange', () => location.reload());

showExample();
await reload();
