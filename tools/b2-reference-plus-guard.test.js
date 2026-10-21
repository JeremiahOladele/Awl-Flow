const assert=require('node:assert/strict'),test=require('node:test');
const base=require('./b2-reference'),guard=require('./b2-reference-plus-guard');
test('no windows stays exactly original, all four edges and interior',()=>{
 const c=base.fixtures().find(c=>c.name==='no-windows').config;
 const a=base.reference().api,b=guard.reference().api;a.configure(c);b.configure(c);
 const A=a.frame(),B=b.frame();for(const x of [0,.125,1,18,26,480,934,959.5,960])for(const y of [0,.125,18,26,270,514,539.5,540])assert.equal(b.sample(x,y,B),a.sample(x,y,A));
});
test('straight taskbar span suppresses only its edge; corner start and end remain original',()=>{
 const c=base.fixtures().find(c=>c.name==='taskbar-bottom').config;
 const a=base.reference().api,b=guard.reference().api;a.configure(c);b.configure(c);const A=a.frame(),B=b.frame();
 assert.deepEqual(b.guard_weights(480,539.5),[0,0,1,0]);
 assert(b.sample(480,539.875,B)>0);assert(a.sample(480,539.875,A)<0);
 for(const x of [0,1,17,18,942,943,959,960])assert.equal(b.sample(x,539.5,B),a.sample(x,539.5,A));
});
test('C1 taper is zero at protected corner boundaries and full at plateau',()=>{
 const b=guard.reference().api;b.configure(base.fixtures().find(c=>c.name==='taskbar-bottom').config);
 assert.equal(b.guard_weights(18,540)[2],0);assert.equal(b.guard_weights(38,540)[2],1);
 assert.equal(b.guard_weights(942,540)[2],0);assert.equal(b.guard_weights(922,540)[2],1);
 assert(Math.abs(b.guard_weights(18+1e-4,540)[2]/1e-4)<1e-5);
});
test('protected corners and non-reaching windows preserve original scalar path',()=>{
 for(const name of ['inside-margin','outside-influence','no-windows']){
 const c=base.fixtures().find(c=>c.name===name).config,a=base.reference().api,b=guard.reference().api;a.configure(c);b.configure(c);const A=a.frame(),B=b.frame();
 for(const x of [0,.5,18,26,300,480,660,934,959.5,960])for(const y of [0,.5,18,26,270,514,539.5,540])assert.equal(b.sample(x,y,B),a.sample(x,y,A));
 }
});
