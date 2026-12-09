import test from 'node:test';
import assert from 'node:assert/strict';
import { installNavigationPointer, installControlButtons } from './navigation-pointer.js';

function harness(rect = { left: 10, top: 20, width: 720, height: 480 }, pointer) {
    const handlers = new Map(), clicks = [];
    let cancelled = 0;
    const document = { addEventListener: (type, fn) => handlers.set(type, fn), hidden: false };
    const window = { addEventListener: (type, fn) => handlers.set(type, fn) };
    const canvas = { width: rect.width, height: rect.height, id: 'game-canvas', getBoundingClientRect: () => rect, setPointerCapture() {} };
    installNavigationPointer({ click: (x, y) => clicks.push([x, y]), cancel: () => cancelled++, pointer, document, window });
    const send = (type, extra = {}) => handlers.get(type)({ pointerId: 1, isPrimary: true, button: 0, clientX: 370, clientY: 260, target: canvas, ...extra });
    return { clicks, send, document, canvas, cancelled: () => cancelled };
}

test('scales desktop and narrow canvas taps into framebuffer coordinates', () => {
    for (const width of [720, 300]) {
        const h = harness({ left: 0, top: 0, width, height: width * 2 / 3 });
        const event = { clientX: width / 2, clientY: width / 3 };
        h.send('pointerdown', event); h.send('pointerup', event);
        assert.deepEqual(h.clicks, [[120, 80]]);
    }
});

test('forwards down, move and release to shared game without synthesizing a map click', () => {
    const events = [];
    const h = harness(undefined, (...args) => events.push(args));
    h.send('pointerdown'); h.send('pointermove'); h.send('pointerup');
    assert.deepEqual(events, [[0, 1, 120, 80], [1, 1, 120, 80], [2, 1, 120, 80]]);
    assert.deepEqual(h.clicks, []);
    events.length = 0;
    h.send('pointerdown'); h.send('pointermove', { clientX: 400 }); h.send('pointerup');
    assert.equal(events.some(e => e[0] === 2), false);
    assert.equal(events.some(e => e[0] === 3), true);
});

test('rejects drags, right clicks, controls and multi-finger gestures', () => {
    for (const event of [{ button: 2 }, { target: { id: 'virtual-pad' } }]) {
        const h = harness(); h.send('pointerdown', event); h.send('pointerup', event);
        assert.deepEqual(h.clicks, []);
    }
    const drag = harness(); drag.send('pointerdown'); drag.send('pointermove', { clientX: 400 });
    drag.send('pointerup'); assert.deepEqual(drag.clicks, []);
    const multi = harness(); multi.send('pointerdown');
    multi.send('pointerdown', { pointerId: 2, isPrimary: false });
    multi.send('pointerup', { pointerId: 2, isPrimary: false }); multi.send('pointerup');
    assert.deepEqual(multi.clicks, []); assert.equal(multi.cancelled(), 1);
});

test('filters letterboxing and cancels interrupted gestures', () => {
    const h = harness({ left: 0, top: 0, width: 720, height: 720 });
    h.send('pointerdown', { clientY: 30 }); h.send('pointerup', { clientY: 30 });
    assert.deepEqual(h.clicks, []);
    for (const type of ['pointercancel', 'blur', 'keydown']) {
        h.send('pointerdown'); h.send(type); h.send('pointerup');
    }
    h.document.hidden = true; h.send('visibilitychange');
    assert.deepEqual(h.clicks, []); assert.equal(h.cancelled(), 4);
});

test('rejects integer-scale black bars and maps CSS sizes at high DPI', () => {
    const h = harness({ left: 0, top: 0, width: 680, height: 453 });
    h.send('pointerdown', { clientX: 50 }); h.send('pointerup', { clientX: 50 });
    assert.deepEqual(h.clicks, []);
    h.send('pointerdown', { clientX: 356, clientY: 226.5 });
    h.send('pointerup', { clientX: 356, clientY: 226.5 });
    assert.deepEqual(h.clicks, [[128, 80]]);
});

test('uses physical backing dimensions at device pixel ratio two', () => {
    const h = harness({ left: 0, top: 0, width: 350, height: 233 });
    h.canvas.width = 700; h.canvas.height = 466;
    h.send('pointerdown', { clientX: 191, clientY: 116.5 });
    h.send('pointerup', { clientX: 191, clientY: 116.5 });
    assert.deepEqual(h.clicks, [[136, 80]]);
});

test('maps the visible B control to one real X key press on the canvas', () => {
    const listeners = new Map(), events = [];
    class KeyboardEvent {
        constructor(type, init) { this.type = type; Object.assign(this, init); events.push(this); }
    }
    const canvas = { tabIndex: 0, focus() { this.focused = true; }, dispatchEvent(event) { this.lastEvent = event; } };
    const button = { addEventListener(type, fn) { listeners.set(type, fn); } };
    const document = {
        getElementById(id) { return id === 'control-b' ? button : id === 'game-canvas' ? canvas : null; },
    };
    const window = { KeyboardEvent, setTimeout(fn) { fn(); } };
    installControlButtons({ document, window });
    listeners.get('click')();
    assert.equal(canvas.focused, true);
    assert.deepEqual(events.map(e => [e.type, e.code, e.key, e.bubbles, e.cancelable]), [
        ['keydown', 'KeyX', 'x', true, true],
        ['keyup', 'KeyX', 'x', true, true],
    ]);
});
