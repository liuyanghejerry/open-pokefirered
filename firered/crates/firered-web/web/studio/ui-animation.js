// 60 Hz game ticks, shared contract with studio_ui::ImageAnimation.
export function imageFrameAt(layer,time){
 const a=layer.animation,n=a?.frames?.length;
 if(!n||!Number.isFinite(a.ticks)||a.ticks<1||time<a.delay)return layer.frame;
 const step=Math.max(0,Math.floor((time-a.delay)/a.ticks));
 let i=step%n;
 if(a.mode==='once')i=Math.min(step,n-1);
 else if(a.mode==='ping_pong'&&n>1){const phase=step%(2*n-2);i=phase<n?phase:2*n-2-phase;}
 return a.frames[i];
}
