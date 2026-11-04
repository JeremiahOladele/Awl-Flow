// Executes the pinned reference's own script; no copied distance-field implementation.
const fs = require('node:fs');
const vm = require('node:vm');
const path = require('node:path');
const crypto = require('node:crypto');
const zlib = require('node:zlib');
function reference() {
  const source = fs.readFileSync(path.join(__dirname, '../design/awl-border-mockup.html'), 'utf8');
  const sha256=crypto.createHash('sha256').update(source).digest('hex');
  if(sha256!=='907bf05a720165bb1fbaab2b9415a43778599aa91662b857337f6b0b38781a24')throw new Error('Pinned HTML source hash changed; review before replacing the oracle');
  const script = source.match(/<script>([\s\S]*?)<\/script>/)[1];
  function element() { return {style:{},append(){},addEventListener(){},querySelector(){return element();},getContext(){return {createImageData(w,h){return {data:new Uint8ClampedArray(w*h*4)};}};}}; }
  const sandbox = {Math, document:{getElementById:element,createElement:element}, requestAnimationFrame(){}, Event:function(){}};
  vm.createContext(sandbox);
  vm.runInContext(script + `\n globalThis.referenceAdapter = { configure(c) { T.t=c.thickness; S.cor=c.inner_corner_radius; S.fil=c.end_fillet; G.splice(0,G.length,...c.gaps.map(g=>({c:g.center_pct,w:g.width_pct}))); secs.splice(0,secs.length); Object.assign(win,{x0:1000000,y0:1000000,x1:1000010,y1:1000010}); }, configureSections(items, windowRect, merge=40) { S.mer=merge; secs.splice(0,secs.length,...items.map(s=>({p:s.p,d:s.depth,de:s.current_depth??s.depth,l:s.label||s.id,ox:0,oy:0,drag:0,back:0,g:[0,0]}))); if(windowRect) Object.assign(win,windowRect); }, sectionDepths(){return secs.map(s=>pushDepth(s))}, frame, fld, borderIntervals, sd, smin };`, sandbox);
  return {api:sandbox.referenceAdapter,sha256};
}
function crc32(buffer) { let c=0xffffffff; for(const b of buffer){c^=b;for(let i=0;i<8;i++)c=(c>>>1)^((c&1)?0xedb88320:0);}return (c^0xffffffff)>>>0; }
function chunk(name, data) {const n=Buffer.from(name);const h=Buffer.alloc(4);h.writeUInt32BE(data.length);const tail=Buffer.alloc(4);tail.writeUInt32BE(crc32(Buffer.concat([n,data])));return Buffer.concat([h,n,data,tail]);}
function writePng(filename,w,h,rgba){const ih=Buffer.alloc(13);ih.writeUInt32BE(w);ih.writeUInt32BE(h,4);ih[8]=8;ih[9]=6;const rows=Buffer.alloc(h*(w*4+1));for(let y=0;y<h;y++)Buffer.from(rgba.buffer,rgba.byteOffset+y*w*4,w*4).copy(rows,y*(w*4+1)+1);fs.writeFileSync(filename,Buffer.concat([Buffer.from([137,80,78,71,13,10,26,10]),chunk('IHDR',ih),chunk('IDAT',zlib.deflateSync(rows)),chunk('IEND',Buffer.alloc(0))]));}
function render(api,w=960,h=540,scale=1){const F=api.frame();const rgba=new Uint8Array(w*h*4);for(let y=0;y<h;y++)for(let x=0;x<w;x++){const v=api.fld((x+.5)/scale,(y+.5)/scale,F);const i=(y*w+x)*4;rgba[i]=24;rgba[i+1]=37;rgba[i+2]=45;rgba[i+3]=Math.round(Math.max(0,Math.min(1,.5-v*scale/2))*245);}return rgba;}
module.exports={reference,writePng,render};
