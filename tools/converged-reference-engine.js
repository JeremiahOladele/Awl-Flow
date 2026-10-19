// Native-independent bounded area integrator. Requires reviewed proof callbacks.
'use strict';
const I=require('./converged-reference-interval');
const R=require('./converged-reference-rational');
const LIMITS=Object.freeze({epsilon:1/1020,maxDepth:20,maxPixelEvaluations:262144,maxCaseEvaluations:100000000});
class CaseBudget{constructor(limit=LIMITS.maxCaseEvaluations){this.limit=limit;this.used=0;}take(){if(this.used>=this.limit)return false;this.used++;return true;}}
function opaqueCells(pixel,rects){const xs=[pixel.x0,pixel.x1],ys=[pixel.y0,pixel.y1];for(const r of rects){for(const x of [r.x0,r.x1])if(x>pixel.x0&&x<pixel.x1)xs.push(x);for(const y of [r.y0,r.y1])if(y>pixel.y0&&y<pixel.y1)ys.push(y);}const uniq=a=>[...new Set(a)].sort((a,b)=>a-b),xx=uniq(xs),yy=uniq(ys),cells=[];for(let j=0;j<yy.length-1;j++)for(let i=0;i<xx.length-1;i++){const c={x0:xx[i],x1:xx[i+1],y0:yy[j],y1:yy[j+1],depth:0},x=(c.x0+c.x1)/2,y=(c.y0+c.y1)/2;c.excluded=rects.some(r=>x>r.x0&&x<r.x1&&y>r.y0&&y<r.y1);cells.push(c);}return cells;}
function area(c){return I.mul(I.sub(I.exact(c.x1),I.exact(c.x0)),I.sub(I.exact(c.y1),I.exact(c.y0)));}
class Heap{constructor(){this.a=[];}better(x,y){return x.area.hi>y.area.hi||x.area.hi===y.area.hi&&x.order<y.order;}push(c){let k=this.a.length;this.a.push(c);while(k){const p=(k-1)>>1;if(!this.better(c,this.a[p]))break;this.a[k]=this.a[p];k=p;}this.a[k]=c;}pop(){if(!this.a.length)return null;const v=this.a[0],z=this.a.pop();if(!this.a.length)return v;let k=0;while(k*2+1<this.a.length){let n=k*2+1;if(n+1<this.a.length&&this.better(this.a[n+1],this.a[n]))n++;if(!this.better(this.a[n],z))break;this.a[k]=this.a[n];k=n;}this.a[k]=z;return v;}}
function integratePixel({pixel,proof,opaque=[],caseBudget=new CaseBudget(),limits=LIMITS}){
 // All protocol bounds are fractions of ONE physical pixel, no rounded divide.
 if(pixel.x1-pixel.x0!==1||pixel.y1-pixel.y0!==1)throw Error('Expected 1x1 physical pixel');
 const heap=new Heap(),breakdown={bounds:0,exact_area:0,scalar:0};let lower=0,upper=0,order=0,calls=0,negativeWitnesses=0,exactCertificates=0,zeroCells=0,insideCells=0,reason=null,exactTotal=R.zero;
 const addBounds=(lo,hi)=>{lower=I.nextDown(lower+lo);upper=I.nextUp(upper+hi);};
 function classify(c){c.area=area(c);c.order=order++;if(c.excluded){zeroCells++;return true;}if(calls>=limits.maxPixelEvaluations||!caseBudget.take()){reason=calls>=limits.maxPixelEvaluations?'pixel-evaluation-budget':'case-evaluation-budget';heap.push(c);addBounds(0,c.area.hi);return false;}calls++;
  // callback must enclose the entire continuous field over this cell, using
  // outward arithmetic; the scalar original-script value is checked separately.
  breakdown.bounds++;const b=I.valid(proof.bounds(c));if(b.hi<0){insideCells++;negativeWitnesses++;exactTotal=R.add(exactTotal,R.cellArea(c));addBounds(Math.max(0,c.area.lo),c.area.hi);return true;}if(b.lo>=0){zeroCells++;return true;}
  let cert=null;if(proof.exactArea){if(calls>=limits.maxPixelEvaluations||!caseBudget.take()){reason=calls>=limits.maxPixelEvaluations?'pixel-evaluation-budget':'case-evaluation-budget';heap.push(c);addBounds(0,c.area.hi);return false;}calls++;breakdown.exact_area++;cert=proof.exactArea(c);}if(cert){if(cert.kind!=='exact-affine-rational'||!cert.proof||!cert.rational)throw Error('Unreviewed exact-area certificate');if(typeof cert.rational.n!=='bigint'||typeof cert.rational.d!=='bigint'||cert.rational.d<=0n||!Number.isFinite(cert.lo)||!Number.isFinite(cert.hi)||cert.lo<0||cert.hi>c.area.hi||cert.lo>cert.hi||R.cmp(cert.rational,R.zero)<0||R.cmp(cert.rational,R.cellArea(c))>0||R.cmp(cert.rational,R.fromNumber(cert.lo))<0||R.cmp(cert.rational,R.fromNumber(cert.hi))>0)throw Error('Invalid exact area');exactCertificates++;exactTotal=R.add(exactTotal,cert.rational);addBounds(cert.lo,cert.hi);if(cert.rational.n>0n)negativeWitnesses++;return true;}
  // Raw IEEE point values are diagnostics, never real-expression support proofs.
  if(proof.point){if(calls>=limits.maxPixelEvaluations||!caseBudget.take()){reason=calls>=limits.maxPixelEvaluations?'pixel-evaluation-budget':'case-evaluation-budget';heap.push(c);addBounds(0,c.area.hi);return false;}calls++;breakdown.scalar++;const mid=proof.point((c.x0+c.x1)/2,(c.y0+c.y1)/2);if(!Number.isFinite(mid)||mid<b.lo||mid>b.hi)throw Error('Original scalar outside proof enclosure');}
  heap.push(c);addBounds(0,c.area.hi);return true;
 }
 for(const c of opaqueCells(pixel,opaque))classify(c);
 function result(){const lo=Math.max(0,lower),hi=Math.min(1,upper),lr=R.fromNumber(lo),ur=R.fromNumber(hi),qlo=R.byte(lr),qhi=R.byte(ur),width=I.nextUp(hi-lo),complete=heap.a.length===0,exactCoverage=complete?exactTotal:null,small=R.cmp(R.sub(ur,lr),R.norm(1n,1020n))<=0,quantized=small&&(qlo===qhi||complete);
  const support=lo>0||negativeWitnesses?'PRESENT':hi===0||complete&&exactCoverage.n===0n?'ABSENT':'UNKNOWN';return {status:!reason&&quantized&&support!=='UNKNOWN'?'RESOLVED':'UNRESOLVED',lo,hi,width,alpha:quantized?(complete?R.byte(exactCoverage):qlo):null,support,negative_witnesses:negativeWitnesses,exact_certificates:exactCertificates,exact_coverage:exactCoverage?{n:String(exactCoverage.n),d:String(exactCoverage.d)}:null,inside_cells:insideCells,zero_cells:zeroCells,evaluations:calls,evaluation_breakdown:{...breakdown},unresolved_cells:heap.a.length,reason};}
 for(;;){const out=result();if(out.status==='RESOLVED')return out;if(reason)return out;const c=heap.pop();if(!c){out.reason='quantization-or-support-not-proved';return out;}if(c.depth>=limits.maxDepth){reason='depth-budget';heap.push(c);return result();}
  // Remove only this cell's conservative unresolved area. Outward rounding
  // preserves enclosure despite accumulated floating summation error.
  upper=I.nextUp(upper-c.area.hi);const mx=(c.x0+c.x1)/2,my=(c.y0+c.y1)/2;
  const children=[{x0:c.x0,y0:c.y0,x1:mx,y1:my},{x0:mx,y0:c.y0,x1:c.x1,y1:my},{x0:c.x0,y0:my,x1:mx,y1:c.y1},{x0:mx,y0:my,x1:c.x1,y1:c.y1}];
  for(let i=0;i<children.length;i++){const child={...children[i],depth:c.depth+1};if(!classify(child)){for(const r of children.slice(i+1)){const z={...r,depth:c.depth+1,area:area(r),order:order++};heap.push(z);addBounds(0,z.area.hi);}break;}}
 }
}
module.exports={LIMITS,CaseBudget,opaqueCells,integratePixel};
