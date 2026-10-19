'use strict';
const {rational:fromNumber}=require('./converged-reference-interval');
const gcd=(a,b)=>{a=a<0n?-a:a;b=b<0n?-b:b;while(b){const t=a%b;a=b;b=t;}return a;};
function norm(n,d){if(!d)throw Error('Zero rational denominator');if(d<0n){n=-n;d=-d;}const g=gcd(n,d);return {n:n/g,d:d/g};}
const zero={n:0n,d:1n},one={n:1n,d:1n};
const add=(a,b)=>norm(a.n*b.d+b.n*a.d,a.d*b.d),neg=a=>({n:-a.n,d:a.d}),sub=(a,b)=>add(a,neg(b));
const mul=(a,b)=>norm(a.n*b.n,a.d*b.d),div=(a,b)=>norm(a.n*b.d,a.d*b.n);
const cmp=(a,b)=>a.n*b.d<b.n*a.d?-1:a.n*b.d>b.n*a.d?1:0;
const numeric=a=>Number(a.n)/Number(a.d);
function byte(a){if(a.n<0n||a.n>a.d)throw Error('Coverage outside unit interval');return Number((a.n*510n+a.d)/(2n*a.d));}
function cellArea(c){return mul(sub(fromNumber(c.x1),fromNumber(c.x0)),sub(fromNumber(c.y1),fromNumber(c.y0)));}
// Exact polygon clipping by a*x+b*y+c<0, with rational coefficients/vertices.
function affineArea(cell,coeff){let p=[[cell.x0,cell.y0],[cell.x1,cell.y0],[cell.x1,cell.y1],[cell.x0,cell.y1]].map(p=>p.map(fromNumber));const [a,b,c]=coeff.map(v=>typeof v==='number'?fromNumber(v):v),f=p=>add(add(mul(a,p[0]),mul(b,p[1])),c),out=[];
 for(let i=0;i<p.length;i++){const u=p[i],v=p[(i+1)%p.length],fu=f(u),fv=f(v),inside=fu.n<0n,next=fv.n<0n;if(inside)out.push(u);if(inside!==next){const t=div(fu,sub(fu,fv));out.push([add(u[0],mul(t,sub(v[0],u[0]))),add(u[1],mul(t,sub(v[1],u[1])))]);}}
 let s=zero;for(let i=0;i<out.length;i++){const u=out[i],v=out[(i+1)%out.length];s=add(s,sub(mul(u[0],v[1]),mul(v[0],u[1])));}if(s.n<0n)s=neg(s);return div(s,fromNumber(2));
}
module.exports={fromNumber,norm,zero,one,add,neg,sub,mul,div,cmp,numeric,byte,cellArea,affineArea};
