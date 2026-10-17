// B2 independent oracle: original pinned script math, with explicit multi-window extension.
const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm'),crypto=require('node:crypto');
const {writePng}=require('./reference-renderer');
const SOURCE_SHA='907bf05a720165bb1fbaab2b9415a43778599aa91662b857337f6b0b38781a24';
function reference({cacheMath=true}={}){
 const source=fs.readFileSync(path.join(__dirname,'../design/awl-border-mockup.html'),'utf8');
 const sha256=crypto.createHash('sha256').update(source).digest('hex');if(sha256!==SOURCE_SHA)throw Error('Pinned original HTML changed');
 const script=source.match(/<script>([\s\S]*?)<\/script>/)[1];
 function el(){return {style:{},append(){},addEventListener(){},querySelector(){return el();},getContext(){return {createImageData(w,h){return {data:new Uint8ClampedArray(w*h*4)}}}}}};
 const box={Math,document:{getElementById:el,createElement:el},requestAnimationFrame(){},Event:function(){}};
 vm.createContext(box);
 // Cache the exact same host Math object in the VM lexical environment.
 // This avoids VM global-proxy lookups; no reference formula is rewritten.
 // cacheMath:false preserves the previous execution path for equivalence tests.
 if(cacheMath)vm.runInContext('const Math=globalThis.Math;',box);
 vm.runInContext(script+`\n
 let b2Windows=[],b2Opaque=[],b2Spec={margin:14,smoothing:12,corner_radius:18},b2FullCover=false;
 globalThis.b2Adapter={
 configure(c){T.t=c.thickness;S.cor=c.inner_corner_radius;S.fil=c.end_fillet;
 G.splice(0,G.length,...c.gaps.map(g=>({c:g.center_pct,w:g.width_pct})));secs.splice(0,secs.length);
 b2Spec=c.window_spec;b2Windows=[...c.windows].sort((a,b)=>a.creation_id-b.creation_id);b2Opaque=c.opaque_rects||[];
 b2FullCover=b2Windows.some(w=>w.x0<=0&&w.y0<=0&&w.x1>=W&&w.y1>=H);
 const first=b2Windows[0]||{x0:1000000,y0:1000000,x1:1000010,y1:1000010};Object.assign(win,first);
 },
 frame(){const F=frame();F.windows=b2Windows.map(w=>[(w.x0+w.x1)/2,(w.y0+w.y1)/2,(w.x1-w.x0)/2+b2Spec.margin,(w.y1-w.y0)/2+b2Spec.margin]);return F},
 original(x,y,F){return fld(x,y,F)},
 generalized(x,y,F){let db=1e9;for(const b of F.B)db=smin(db,sd(x,y,b,14),S.cor);
 for(const w of F.windows)db=smax(db,-sd(x,y,w,b2Spec.corner_radius),b2Spec.smoothing);
 const fil=smin(db,Math.min(x,y,W-x,H-y),F.k);return Math.min(fil,db)},
 sample(x,y,F){if(b2FullCover||b2Opaque.some(w=>x>=w.x0&&x<=w.x1&&y>=w.y0&&y<=w.y1))return 1e9;return this.generalized(x,y,F)},
 fld(x,y,F){return this.sample(x,y,F)},
 full_cover(){return b2FullCover},borderIntervals,sd,smin,smax
 };`,box);
 return {api:box.b2Adapter,sha256};
}
const bite=(creation_id,x0,y0,x1,y1)=>({creation_id,x0,y0,x1,y1});
const base={thickness:26,inner_corner_radius:28,end_fillet:20,border_box_corner_radius:14,gaps:[],window_spec:{margin:14,smoothing:12,corner_radius:18}};
function fixtures(){return [
 ['top-bite',[bite(1,300,-20,660,90)]],['right-bite',[bite(1,850,160,980,400)]],
 ['bottom-bite',[bite(1,300,460,660,560)]],['left-bite',[bite(1,-20,170,120,400)]],
 ['top-left-corner',[bite(1,-20,-20,180,140)]],['bottom-right-corner',[bite(1,820,420,980,560)]],
 ['inside-margin',[bite(1,300,38,660,180)]],['outside-influence',[bite(1,300,100,660,400)]],
 ['workarea-maximized',[bite(1,0,0,960,500)],{opaque_rects:[bite(1,0,0,960,500)]}],
 ['workarea-normal-bounds',[bite(1,0,0,960,500)]],['taskbar-bottom',[bite(1,0,500,960,540)]],
 ['maximized-right-half',[bite(1,480,0,960,540)],{opaque_rects:[bite(1,480,0,960,540)]}],
 ['workarea-plus-taskbar',[bite(1,0,0,960,500),bite(2,0,500,960,540)]],
 ['full-monitor-maximized',[bite(1,0,0,960,540)]],
 ['overlap-stable-order',[bite(2,420,-4,720,140),bite(1,300,6,600,140),bite(3,360,0,640,100)]],
 ['overlap-reversed-creation',[bite(1,420,-4,720,140),bite(2,300,6,600,140),bite(3,360,0,640,100)]],
 ['two-half-monitor-windows',[bite(1,0,0,480,540),bite(2,480,0,960,540)]],
 ['gap-plus-window',[bite(1,300,-20,660,90)],{gaps:[{center_pct:16,width_pct:6}]}],
 ['zero-smoothing',[bite(1,300,-20,660,90)],{window_spec:{margin:14,smoothing:0,corner_radius:18}}],
 ['custom-margin-radius',[bite(1,300,-20,660,90)],{window_spec:{margin:22,smoothing:20,corner_radius:10}}],
 ['no-windows',[]]
 ].map(([name,windows,extra])=>({name,config:{...base,...extra,windows}}));}
function render(api,scale=1){const w=Math.round(960*scale),h=Math.round(540*scale),F=api.frame(),rgba=new Uint8Array(w*h*4);for(let y=0;y<h;y++)for(let x=0;x<w;x++){const v=api.sample((x+.5)/scale,(y+.5)/scale,F)*scale,i=(y*w+x)*4;rgba[i]=24;rgba[i+1]=37;rgba[i+2]=45;rgba[i+3]=Math.round(Math.max(0,Math.min(1,.5-v/2))*255);}return {w,h,rgba};}
module.exports={reference,fixtures,render,writePng,bite,SOURCE_SHA};
