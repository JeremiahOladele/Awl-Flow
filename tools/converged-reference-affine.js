// Whole-cell proof of affine branches of the ORIGINAL REAL expression.
// This is neither a point evaluator nor a plane fit. See protocol revision 2.
'use strict';
const I=require('./converged-reference-interval'),R=require('./converged-reference-rational');
const zero=R.zero,one=R.one;
function ratBounds(r){let x=R.numeric(r);if(!Number.isFinite(x))throw Error('Rational conversion requires unsupported exponent');let lo=x,hi=x,n=0;while(R.cmp(R.fromNumber(lo),r)>0){if(++n>64)throw Error('Rational lower bracket failed');lo=I.nextDown(lo);}while(R.cmp(R.fromNumber(hi),r)<0){if(++n>64)throw Error('Rational upper bracket failed');hi=I.nextUp(hi);}return {lo,hi};}
function N(v,a=null){if(a&&a[0].n===0n&&a[1].n===0n)v=ratBounds(a[2]);return {v,a};}
const constants=new Map();
function C(x){const key=Object.is(x,-0)?'-0':x;if(constants.has(key))return constants.get(key);const node=N(I.exact(x),Object.freeze([zero,zero,R.fromNumber(x)]));Object.freeze(node.v);Object.freeze(node);if(constants.size>=4096)constants.clear();constants.set(key,node);return node;}
const same=(a,b)=>a&&b&&a.every((v,i)=>R.cmp(v,b[i])===0);
const add=(a,b)=>N(I.add(a.v,b.v),a.a&&b.a?a.a.map((v,i)=>R.add(v,b.a[i])):null);
const neg=a=>N(I.neg(a.v),a.a?a.a.map(R.neg):null),sub=(a,b)=>add(a,neg(b));
const constant=a=>a.a&&a.a[0].n===0n&&a.a[1].n===0n;
function mul(a,b){let af=null;if(constant(a)&&b.a)af=b.a.map(v=>R.mul(v,a.a[2]));else if(constant(b)&&a.a)af=a.a.map(v=>R.mul(v,b.a[2]));return N(I.mul(a.v,b.v),af);}
function div(a,b){return N(I.div(a.v,b.v),a.a&&constant(b)?a.a.map(v=>R.div(v,b.a[2])):null);}
function min(a,b){if(same(a.a,b.a))return a;if(a.a&&b.a&&R.cmp(a.a[0],b.a[0])===0&&R.cmp(a.a[1],b.a[1])===0)return R.cmp(a.a[2],b.a[2])<=0?a:b;if(a.v.hi<=b.v.lo)return a;if(b.v.hi<=a.v.lo)return b;return N(I.min(a.v,b.v));}
const max=(a,b)=>neg(min(neg(a),neg(b)));
function abs(a){return a.v.lo>=0?a:a.v.hi<=0?neg(a):N(I.abs(a.v));}
function sd(x,y,b,r){const qx=add(sub(abs(sub(x,C(b[0]))),C(b[2])),C(r)),qy=add(sub(abs(sub(y,C(b[1]))),C(b[3])),C(r)),ax=max(qx,C(0)),ay=max(qy,C(0));let norm;
 // sqrt(q*q)=abs(q), proved by branch sign over the WHOLE cell.
 if(qy.v.hi<=0)norm=ax;else if(qx.v.hi<=0)norm=ay;
 else norm=N(I.sqrt(I.add(I.square(ax.v),I.square(ay.v))));
 return sub(add(norm,min(max(qx,qy),C(0))),C(r));}
function smin(a,b,k){if(k<=0)return min(a,b);const h=div(max(sub(C(k),abs(sub(a,b))),C(0)),C(k));return sub(min(a,b),div(mul(mul(h,h),C(k)),C(4)));}
const smax=(a,b,k)=>neg(smin(neg(a),neg(b),k));
function expressionNode({cell,F,config,scale=1,kind='b2'}){const x=N(I.div({lo:cell.x0,hi:cell.x1},I.exact(scale)),[R.div(one,R.fromNumber(scale)),zero,zero]),y=N(I.div({lo:cell.y0,hi:cell.y1},I.exact(scale)),[zero,R.div(one,R.fromNumber(scale)),zero]);let db=C(1e9);for(const b of F.B)db=smin(db,sd(x,y,b,14),config.inner_corner_radius);const ws=kind==='b2'?F.windows:[F.w],spec=kind==='b2'?config.window_spec:{smoothing:12,corner_radius:18};for(const w of ws)db=smax(db,neg(sd(x,y,w,spec.corner_radius)),spec.smoothing);const edge=min(min(x,y),min(sub(C(960),x),sub(C(540),y))),fil=smin(db,edge,F.k);return mul(min(fil,db),C(scale));}
function certificate(args){const n=expressionNode(args);if(!n.a)return null;const rational=R.affineArea(args.cell,n.a),b=ratBounds(rational);return {kind:'exact-affine-rational',rational,lo:Math.max(0,b.lo),hi:b.hi,proof:'Whole-cell real-expression branch proof, exact encoded coefficients; protocol revision 2',coefficients:n.a.map(r=>({n:String(r.n),d:String(r.d)}))};}
module.exports={ratBounds,expressionNode,certificate};
