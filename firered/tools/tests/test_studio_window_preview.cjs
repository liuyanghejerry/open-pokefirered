const assert=require('node:assert/strict');
const {windowRaster}=require('../../crates/firered-web/web/studio/pixel-tools.js');
const sprite=(width,height)=>({width,height,frames:[Array.from({length:width*height},(_,i)=>1+(Math.floor(i/width/8)*(width/8)+Math.floor(i%width/8))%15)]});
const at=(r,col,row)=>r.pixels[row*8*r.width+col*8];
for(const [slot,w,h] of [['dialogue',48,24],['signpost',40,32],['standard',24,24],['user_10',24,24]]){
 const r=windowRaster(sprite(w,h),slot);assert.equal(r.pixels.length,240*48);
 if(w!==24){assert.equal(at(r,10,0),3);assert.equal(at(r,0,1),6);assert.equal(at(r,0,slot==='signpost'?3:4),6);assert.equal(at(r,0,slot==='signpost'?4:3),11);}
 else{assert.equal(at(r,0,0),1);assert.equal(at(r,29,0),3);assert.equal(at(r,0,5),7);assert.equal(at(r,29,5),9);assert.equal(at(r,10,3),0);}
}
// Nonuniform source rows prove bottom tiles flip vertically for field windows.
const s=sprite(48,24);s.frames[0][2*8]=7;s.frames[0][7*48+2*8]=12;
const r=windowRaster(s,'dialogue');assert.equal(at(r,2,0),7);assert.equal(at(r,2,5),12);
console.log('Window preview layout, taper and flipped bottom rows passed.');
