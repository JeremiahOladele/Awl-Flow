'use strict';
const test=require('node:test'),assert=require('node:assert/strict');
const I=require('./converged-reference-interval');
const {integratePixel}=require('./converged-reference-engine');
const pixel={x0:0,y0:0,x1:1,y1:1};
function circle(cx,cy,r){return {point:(x,y)=>Math.hypot(x-cx,y-cy)-r,bounds:c=>I.sub(I.sqrt(I.add(I.square(I.sub({lo:c.x0,hi:c.x1},I.exact(cx))),I.square(I.sub({lo:c.y0,hi:c.y1},I.exact(cy))))),I.exact(r))};}
test('isolated sub-byte negative island is PRESENT despite zero output byte',()=>{
 const radius=.00005,result=integratePixel({pixel,proof:circle(.001,.001,radius)}),known=Math.PI*radius*radius;
 assert(result.lo<=known&&result.hi>=known);assert.equal(result.status,'RESOLVED');assert.equal(result.alpha,0);assert.equal(result.support,'PRESENT');assert(result.negative_witnesses>0);
});
test('near-tangent circle sliver is not erased by zero-byte quantization',()=>{
 const cx=1.1,r=.10001,d=cx-1,known=r*r*Math.acos(d/r)-d*Math.sqrt(r*r-d*d),result=integratePixel({pixel,proof:circle(cx,.5,r)});
 assert(known>0);assert(result.lo<=known&&result.hi>=known);assert.equal(result.status,'RESOLVED');assert.equal(result.alpha,0);assert.equal(result.support,'PRESENT');assert(result.negative_witnesses>0);
});
test('two separated sub-byte islands cannot both vanish behind a sparse-grid plateau',()=>{
 const a=circle(.001,.001,.00005),b=circle(.901,.901,.00005),proof={point:(x,y)=>Math.min(a.point(x,y),b.point(x,y)),bounds:c=>I.min(a.bounds(c),b.bounds(c))},result=integratePixel({pixel,proof}),known=2*Math.PI*.00005*.00005;
 assert(result.lo<=known&&result.hi>=known);assert.equal(result.status,'RESOLVED');assert.equal(result.alpha,0);assert.equal(result.support,'PRESENT');
 // PRESENT establishes positive support, not a complete component inventory.
 // The eventual all-case support/component audit remains separately required.
});
