
const session = new URLSearchParams(location.search).get('studioDebug');
const queue = [];
let active = null;
if (session && session.length <= 128 && parent !== window) {
    addEventListener('message', e => {
        const d = e.data;
        if (e.origin !== location.origin || e.source !== parent ||
            !d || d.type !== 'firered-script-debug' || d.session !== session ||
            typeof d.id !== 'string' || d.id.length > 128) return;
        const encoded = JSON.stringify(d.request);
        if (!encoded || encoded.length > 65536 || queue.length >= 32) {
            parent.postMessage({type:'firered-script-debug-result', session, id:d.id,
                error:'Debugger request limit exceeded'}, location.origin);
            return;
        }
        queue.push({id:d.id, request:d.request});
    });
}
export function studioDebugTake() {
    active = queue.shift() || null;
    return active ? JSON.stringify(active.request) : '';
}
export function studioDebugReply(encoded) {
    if (!active) return;
    parent.postMessage({type:'firered-script-debug-result', session, id:active.id,
        ...JSON.parse(encoded)}, location.origin);
    active = null;
}
