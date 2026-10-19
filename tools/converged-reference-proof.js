// Interval mirror for PROOF ONLY; values still come from original script api.fld.
// Whole-cell affine certificates target the original REAL expression (rev2).
'use strict';
const I=require('./converged-reference-interval');
const {certificate}=require('./converged-reference-affine');
const C=I.exact,Z=C(0);
function sd(x,y,b,r){const qx=I.add(I.sub(I.abs(I.sub(x,C(b[0]))),C(b[2])),C(r)),qy=I.add(I.sub(I.abs(I.sub(y,C(b[1]))),C(b[3])),C(r)),ax=I.max(qx,Z),ay=I.max(qy,Z);return I.sub(I.add(I.sqrt(I.add(I.square(ax),I.square(ay))),I.min(I.max(qx,qy),Z)),C(r));}
function smin(a,b,k){if(k<=0)return I.min(a,b);const h=I.div(I.max(I.sub(C(k),I.abs(I.sub(a,b))),Z),C(k));return I.sub(I.min(a,b),I.div(I.mul(I.square(h),C(k)),C(4)));}
const smax=(a,b,k)=>I.neg(smin(I.neg(a),I.neg(b),k));
function buildProof({api,config,scale=1,kind='b2'}){
 const F=api.frame();if(F.S?.length)throw Error('Sections unsupported by B1/B2 proof');
 const windows=kind==='b2'?F.windows:[F.w],spec=kind==='b2'?config.window_spec:{smoothing:12,corner_radius:18};
 if(!Array.isArray(windows))throw Error('Unexpected source frame windows');
 function expressionBounds(cell){const x=I.div({lo:cell.x0,hi:cell.x1},C(scale)),y=I.div({lo:cell.y0,hi:cell.y1},C(scale));let db=C(1e9);for(const b of F.B)db=smin(db,sd(x,y,b,14),config.inner_corner_radius);for(const w of windows)db=smax(db,I.neg(sd(x,y,w,spec.corner_radius)),spec.smoothing);const edge=I.min(I.min(x,y),I.min(I.sub(C(960),x),I.sub(C(540),y))),fil=smin(db,edge,F.k);return I.mul(I.min(fil,db),C(scale));}
 function bounds(cell){
  if(cell.x0===cell.x1&&cell.y0===cell.y1)return expressionBounds(cell);
  const cx=cell.x0+(cell.x1-cell.x0)/2,cy=cell.y0+(cell.y1-cell.y0)/2;
  // Exactly one full-expression evaluation, at an encoded center. Frozen
  // protocol step 2 permits its 1-Lipschitz physical-radius enclosure. Max
  // endpoint distances cover even a center rounded away from the real midpoint.
  const center=expressionBounds({x0:cx,x1:cx,y0:cy,y1:cy});
  const dx=I.max(I.abs(I.sub(C(cx),C(cell.x0))),I.abs(I.sub(C(cell.x1),C(cx))));
  const dy=I.max(I.abs(I.sub(C(cy),C(cell.y0))),I.abs(I.sub(C(cell.y1),C(cy))));
  const radius=I.sqrt(I.add(I.square(dx),I.square(dy))).hi;
  return {lo:I.nextDown(center.lo-radius),hi:I.nextUp(center.hi+radius)};
 }
 // Opaque/fullcover sentinels must be split outside this continuous proof.
 const point=(x,y)=>(kind==='b2'?api.generalized(x/scale,y/scale,F):api.fld(x/scale,y/scale,F))*scale;
 return {bounds,point,exactArea:cell=>certificate({cell,F,config,scale,kind}),semantics:'Outward center expression plus certified 1-Lipschitz physical-radius bound (protocol step 2); exact affine area of original REAL expression with frozen adapter coefficients, revision 2',affine_certificates_enabled:true};
}
module.exports={sd,smin,smax,buildProof};
