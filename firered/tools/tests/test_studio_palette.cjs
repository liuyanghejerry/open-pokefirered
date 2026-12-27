const assert=require('node:assert/strict');
const {paletteFromRgba}=require('../../crates/firered-web/web/studio/pixel-tools.js');
const first=new Uint8ClampedArray([255,0,128,255,0,0,255,0]);
const second=new Uint8ClampedArray([0,255,255,255,100,20,240,255]);
const palette=paletteFromRgba([first,second]);
assert.equal(palette.length,16);
for(const color of ['#ff0080','#00ffff','#6414f0'])assert(palette.slice(1).includes(color));
assert(!palette.includes('#0000ff'),'fully transparent RGB must not consume a color');
const noisy=new Uint8ClampedArray(160000*4);
for(let i=0;i<160000;i++){noisy[i*4]=i>>16;noisy[i*4+1]=(i>>8)&255;noisy[i*4+2]=i&255;noisy[i*4+3]=255;}
const reduced=paletteFromRgba([noisy]);
assert.equal(reduced.length,16);assert(reduced.every(c=>/^#[0-9a-f]{6}$/.test(c)));
assert.deepEqual(paletteFromRgba([new Uint8ClampedArray(256)]),Array(16).fill('#000000'));
console.log('Shared palette: opaque colors preserved across frames, transparency excluded, large color sets reduced to 15 colors.');
