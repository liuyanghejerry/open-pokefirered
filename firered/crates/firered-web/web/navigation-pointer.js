// Install on the document: the game shell replaces the initial canvas.
export function installNavigationPointer({ click, cancel, pointer, document, window }) {
    const active = new Set();
    let tap = null;
    const point = (event, canvas) => {
        const rect = canvas.getBoundingClientRect();
        const { width, height } = canvas;
        if (!(rect.width > 0 && rect.height > 0 && width > 0 && height > 0)) return null;
        const scale = Math.max(1, Math.floor(Math.min(width / 240, height / 160)));
        const x = ((event.clientX - rect.left) * width / rect.width - (width - 240 * scale) / 2) / scale;
        const y = ((event.clientY - rect.top) * height / rect.height - (height - 160 * scale) / 2) / scale;
        return { x, y };
    };
    const clear = () => { tap = null; active.clear(); pointer?.(3, 0, 0, 0); cancel(); };
    document.addEventListener('pointerdown', event => {
        active.add(event.pointerId);
        if (active.size !== 1 || !event.isPrimary) {
            tap = null;
            pointer?.(3, 0, 0, 0); cancel();
            return;
        }
        if (event.button !== 0 || event.target.id !== 'game-canvas') { tap = null; return; }
        tap = { id: event.pointerId, x: event.clientX, y: event.clientY, canvas: event.target };
        event.target.setPointerCapture(event.pointerId);
        const p = point(event, tap.canvas);
        if (p) pointer?.(0, event.pointerId, p.x, p.y);
    });
    document.addEventListener('pointermove', event => {
        if (tap?.id === event.pointerId) { const p = point(event, tap.canvas); if (p) pointer?.(1, event.pointerId, p.x, p.y); }
        if (tap?.id === event.pointerId && Math.hypot(event.clientX - tap.x, event.clientY - tap.y) > 8) {
            pointer?.(3, 0, 0, 0); tap = null;
        }
    });
    document.addEventListener('pointerup', event => {
        const candidate = tap;
        tap = null;
        active.delete(event.pointerId);
        if (!candidate || candidate.id !== event.pointerId || active.size !== 0
            || Math.hypot(event.clientX - candidate.x, event.clientY - candidate.y) > 8) { pointer?.(3, 0, 0, 0); return; }
        const p = point(event, candidate.canvas);
        if (!p) { pointer?.(3, 0, 0, 0); return; }
        if (pointer) pointer(2, event.pointerId, p.x, p.y);
        else if (p.x >= 0 && p.y >= 0 && p.x < 240 && p.y < 160) click(p.x, p.y);
    });
    document.addEventListener('pointercancel', clear);
    document.addEventListener('keydown', () => { tap = null; pointer?.(3, 0, 0, 0); cancel(); });
    document.addEventListener('visibilitychange', () => { if (document.hidden) clear(); });
    window.addEventListener('blur', clear);
}

export function installControlButtons({ document, window }) {
    const button = document.getElementById('control-b');
    if (!button) return;
    button.addEventListener('click', () => {
        const canvas = document.getElementById('game-canvas');
        if (!canvas) return;
        canvas.tabIndex = 0;
        canvas.focus();
        const init = { code: 'KeyX', key: 'x', bubbles: true, cancelable: true };
        canvas.dispatchEvent(new window.KeyboardEvent('keydown', init));
        window.setTimeout(() => canvas.dispatchEvent(new window.KeyboardEvent('keyup', init)), 60);
    });
}
