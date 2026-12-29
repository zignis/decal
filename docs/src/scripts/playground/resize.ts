const STORAGE_KEY = 'playground-sizes';
/** pix that an arrow key moves a line */
const STEP = 16;

let storage: Storage | undefined;
try {
	storage = localStorage;
} catch (error) {
	// blocked by browser
	console.warn(error);
}

/** has the sizes as custom properties */
const { style } = document.querySelector<HTMLElement>('.playground')!;
style.cssText = storage?.getItem(STORAGE_KEY) ?? '';

for (const line of document.querySelectorAll<HTMLElement>('.playground [role="separator"]')) {
	const panel = document.getElementById(line.getAttribute('aria-controls')!)!;
	const container = line.parentElement!;
	const property = `--${panel.id}-size`;
	// vertical lines are after their panel and horizontal ones before it
	const vertical = line.ariaOrientation === 'vertical';
	const [smaller, larger] = vertical ? ['ArrowLeft', 'ArrowRight'] : ['ArrowDown', 'ArrowUp'];

	const currentSize = () => (vertical ? panel.offsetWidth : panel.offsetHeight);
	const percentage = (size: number) =>
		(size / (vertical ? container.clientWidth : container.clientHeight)) * 100;

	function resize(size: number) {
		style.setProperty(property, `${percentage(Math.max(size, 0))}%`);
		storage?.setItem(STORAGE_KEY, style.cssText);
	}

	line.addEventListener('pointerdown', ({ pointerId }) => line.setPointerCapture(pointerId));

	line.addEventListener('pointermove', ({ buttons, pointerId, clientX, clientY }) => {
		if (buttons !== 1 || !line.hasPointerCapture(pointerId)) return;
		const { left, bottom } = panel.getBoundingClientRect();
		resize(vertical ? clientX - left : bottom - clientY);
	});

	line.addEventListener('keydown', (event) => {
		if (event.key === smaller) resize(currentSize() - STEP);
		else if (event.key === larger) resize(currentSize() + STEP);
		else return;
		event.preventDefault();
	});

	// back to the default size
	line.addEventListener('dblclick', () => {
		style.removeProperty(property);
		storage?.setItem(STORAGE_KEY, style.cssText);
	});

	new ResizeObserver(() => {
		line.ariaValueNow = percentage(currentSize()).toFixed();
	}).observe(panel);
}
