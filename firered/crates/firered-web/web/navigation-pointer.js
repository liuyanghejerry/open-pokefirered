// Install on the document: the game shell replaces the initial canvas.
export function installNavigationPointer({ click, cancel, document, window }) {
    const active = new Set();
    let tap = null;
    const clear = () => { tap = null; active.clear(); cancel(); };
    document.addEventListener('pointerdown', event => {
        active.add(event.pointerId);
        if (active.size !== 1 || !event.isPrimary) {
            tap = null;
            cancel();
            return;
        }
        if (event.button !== 0 || event.target.id !== 'game-canvas') { tap = null; return; }
        tap = { id: event.pointerId, x: event.clientX, y: event.clientY, canvas: event.target };
        event.target.setPointerCapture(event.pointerId);
    });
    document.addEventListener('pointermove', event => {
        if (tap?.id === event.pointerId && Math.hypot(event.clientX - tap.x, event.clientY - tap.y) > 8) {
            tap = null;
        }
    });
    document.addEventListener('pointerup', event => {
        const candidate = tap;
        tap = null;
        active.delete(event.pointerId);
        if (!candidate || candidate.id !== event.pointerId || active.size !== 0
            || Math.hypot(event.clientX - candidate.x, event.clientY - candidate.y) > 8) return;
        const rect = candidate.canvas.getBoundingClientRect();
        // pixels 0.15 uses integer scaling in the physical backing surface,
        // independently of the CSS size and device pixel ratio.
        const { width, height } = candidate.canvas;
        if (!(rect.width > 0 && rect.height > 0 && width > 0 && height > 0)) return;
        const scale = Math.max(1, Math.floor(Math.min(width / 240, height / 160)));
        const px = (event.clientX - rect.left) * width / rect.width;
        const py = (event.clientY - rect.top) * height / rect.height;
        const x = (px - (width - 240 * scale) / 2) / scale;
        const y = (py - (height - 160 * scale) / 2) / scale;
        if (x >= 0 && y >= 0 && x < 240 && y < 160) click(x, y);
    });
    document.addEventListener('pointercancel', clear);
    document.addEventListener('keydown', () => { tap = null; cancel(); });
    document.addEventListener('visibilitychange', () => { if (document.hidden) clear(); });
    window.addEventListener('blur', clear);
}
