// Proof arithmetic only. This module never supplies the original numeric oracle.
'use strict';
const view=new DataView(new ArrayBuffer(8));
// Bounded memoization of exact conversions and already certified sqrt endpoints.
// Cached values are immutable; no field, bound or rounding rule changes.
const CACHE_LIMIT=32768,rationalCache=new Map(),sqrtLowerCache=new Map(),sqrtUpperCache=new Map();
function remember(cache,key,value){if(cache.size>=CACHE_LIMIT)cache.clear();cache.set(key,value);return value;}
// Exact binary64 successor using two unsigned words. This is the same bit
// increment/decrement as the former BigUint64 operation, without allocating
// BigInts for every outward-rounded interval arithmetic operation.
function nextUp(x){if(Number.isNaN(x)||x===Infinity)return x;if(x===0)return Number.MIN_VALUE;view.setFloat64(0,x,false);let high=view.getUint32(0,false),low=view.getUint32(4,false);if(x>0){low=(low+1)>>>0;if(low===0)high=(high+1)>>>0;}else{if(low===0)high=(high-1)>>>0;low=(low-1)>>>0;}view.setUint32(0,high,false);view.setUint32(4,low,false);return view.getFloat64(0,false);}
const nextDown=x=>-nextUp(-x);
const exact=x=>{if(!Number.isFinite(x))throw Error('Nonfinite interval endpoint');return {lo:x,hi:x};};
function valid(a){if(Number.isNaN(a.lo)||Number.isNaN(a.hi)||a.lo>a.hi)throw Error('Invalid interval');return a;}
const add=(a,b)=>valid({lo:nextDown(a.lo+b.lo),hi:nextUp(a.hi+b.hi)});
const neg=a=>({lo:-a.hi,hi:-a.lo});
const sub=(a,b)=>add(a,neg(b));
function mul(a,b){const p=[a.lo*b.lo,a.lo*b.hi,a.hi*b.lo,a.hi*b.hi];return valid({lo:nextDown(Math.min(...p)),hi:nextUp(Math.max(...p))});}
function div(a,b){if(b.lo<=0&&b.hi>=0)throw Error('Interval division across zero');return mul(a,{lo:nextDown(1/b.hi),hi:nextUp(1/b.lo)});}
const min=(a,b)=>({lo:Math.min(a.lo,b.lo),hi:Math.min(a.hi,b.hi)});
const max=(a,b)=>({lo:Math.max(a.lo,b.lo),hi:Math.max(a.hi,b.hi)});
const abs=a=>a.lo>=0?a:a.hi<=0?neg(a):{lo:0,hi:Math.max(-a.lo,a.hi)};
function square(a){if(a.lo>=0)return {lo:Math.max(0,nextDown(a.lo*a.lo)),hi:nextUp(a.hi*a.hi)};if(a.hi<=0)return square(neg(a));return {lo:0,hi:nextUp(Math.max(a.lo*a.lo,a.hi*a.hi))};}
// Exact binary-rational conversion, including subnormals; no decimal tolerance.
function rational(x){if(!Number.isFinite(x))throw Error('Nonfinite rational');const old=rationalCache.get(x);if(old)return old;if(x===0)return remember(rationalCache,x,Object.freeze({n:0n,d:1n}));view.setFloat64(0,x,false);const b=view.getBigUint64(0,false),s=b>>63n?-1n:1n,e=Number((b>>52n)&2047n),m=b&((1n<<52n)-1n);let n=s*(e?m+(1n<<52n):m),power=e?e-1023-52:-1074;return remember(rationalCache,x,Object.freeze(power>=0?{n:n<<BigInt(power),d:1n}:{n,d:1n<<BigInt(-power)}));}
function squareCompare(a,b){const x=rational(a),y=rational(b);const l=x.n*x.n*y.d,r=y.n*x.d*x.d;return l<r?-1:l>r?1:0;}
// Math.sqrt supplies only a candidate. Exact integer comparisons certify the
// enclosing endpoints; this does not assume correctly rounded host Math.sqrt.
function sqrtEndpoint(x,upper){if(x===0||x===Infinity)return x;if(x<0)throw Error('Negative sqrt');const cache=upper?sqrtUpperCache:sqrtLowerCache;if(cache.has(x))return cache.get(x);let z=Math.sqrt(x),tries=0;if(!Number.isFinite(z)||z<0)throw Error('Invalid sqrt candidate');while(upper?squareCompare(z,x)<0:squareCompare(z,x)>0){if(++tries>64)throw Error('Uncertifiable sqrt candidate');z=upper?nextUp(z):nextDown(z);}return remember(cache,x,z);}
const sqrt=a=>valid({lo:sqrtEndpoint(Math.max(0,a.lo),false),hi:sqrtEndpoint(Math.max(0,a.hi),true)});
module.exports={nextUp,nextDown,exact,valid,add,neg,sub,mul,div,min,max,abs,square,sqrt,rational,squareCompare};
