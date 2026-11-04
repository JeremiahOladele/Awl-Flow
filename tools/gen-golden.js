// Node-only B1 oracle. Original mockup script runs in a VM with inert DOM/RAF.
const fs=require('node:fs');const path=require('node:path');
const {reference,render,writePng}=require('./reference-renderer');
// B3 numeric fixtures reuse the same pinned-script VM and original frame/fld/pushDepth.
if(process.argv.includes('--b3')){
 const out=path.resolve(__dirname,'../docs/evidence/b3/geometry');fs.mkdirSync(out,{recursive:true});
 const {api,sha256}=reference();
 const base={thickness:26,inner_corner_radius:28,end_fillet:20,border_box_corner_radius:14,gaps:[]};
 const distant={x0:1000000,y0:1000000,x1:1000010,y1:1000010};
 const sections=[
  {id:'top',label:'Dashboard',edge:'top',from:240,to:600,p:[8,20],depth:150,corner_radius:20},
  {id:'right',label:'Media',edge:'right',from:120,to:360,p:[36,44],depth:130,corner_radius:20},
  {id:'bottom',label:'Launcher',edge:'bottom',from:150,to:480,p:[66,77],depth:90,corner_radius:20},
  {id:'left',label:'Left',edge:'left',from:180,to:360,p:[88,94],depth:120,corner_radius:20}];
 const windows=[{x0:300,y0:100,x1:660,y1:400},{x0:860,y0:170,x1:940,y1:400},
  {x0:200,y0:460,x1:660,y1:520},{x0:70,y0:200,x1:660,y1:400}];
 const cases=[];
 for(let i=0;i<4;i++)for(const pushed of [false,true]){
  const c=sections[i],win=pushed?windows[i]:distant;
  api.configure(base);api.configureSections([c],win);const target=api.sectionDepths()[0];
  const item={...c,current_depth:pushed?target:c.depth};api.configureSections([item],win);
  cases.push({name:c.edge+(pushed?'-pushed':'-attached'),sections:[item],window:win,push_targets:[target]});
 }
 cases.push({name:'sample-three',sections:sections.slice(0,3),window:distant});
 cases.push({name:'overlap-order-forward',sections:[sections[0],{...sections[0],id:'overlap',from:540,to:720,p:[18,24],depth:90}],window:distant});
 cases.push({name:'overlap-order-reversed',sections:[{...sections[0],id:'overlap',from:540,to:720,p:[18,24],depth:90},sections[0]],window:distant});
 const output={source_sha256:sha256,width:960,height:540,tolerance:1e-9,method:'Existing original-script frame/fld/pushDepth; attached boxes and final union untouched',cases:[]};
 for(const c of cases){api.configure(base);api.configureSections(c.sections,c.window);const F=api.frame(),samples=[];
  for(let y=.5;y<540;y+=13)for(let x=.5;x<960;x+=17)samples.push([x,y,api.fld(x,y,F)]);
  for(let x=.5;x<960;x+=7)for(const y of [20.5,25.5,50.5,89.5,119.5,129.5,149.5,390.5,409.5,449.5,513.5,519.5])samples.push([x,y,api.fld(x,y,F)]);
  output.cases.push({...c,push_targets:api.sectionDepths(),samples});
 }
 fs.writeFileSync(path.join(out,'goldens.json'),JSON.stringify(output));
 console.log(JSON.stringify({cases:output.cases.length,samples:output.cases.reduce((n,c)=>n+c.samples.length,0),source_sha256:sha256}));
 process.exit(0);
}
const out=path.resolve(__dirname,'../docs/evidence/b1/geometry');fs.mkdirSync(out,{recursive:true});
const {api,sha256}=reference();
const base={thickness:26,inner_corner_radius:28,end_fillet:20,border_box_corner_radius:14,gaps:[]};
const gap=(center_pct,width_pct)=>({center_pct,width_pct});
const cases=[['full',{}],['one-gap',{gaps:[gap(16,6)]}],['right-middle-gap',{gaps:[gap(40,6)]}],['three-gaps',{gaps:[gap(25,6),gap(58,6),gap(88,6)]}],['top-right-corner',{gaps:[gap(32,6)]}],['bottom-right-corner',{gaps:[gap(50,6)]}],['bottom-left-corner',{gaps:[gap(82,6)]}],['origin-wrap',{gaps:[gap(0,6)]}],['overlapping-gaps',{gaps:[gap(20,8),gap(23,8)]}],['fillet-cap',{thickness:8,end_fillet:100}],['hard-union',{inner_corner_radius:0,end_fillet:0}],['wide-border',{thickness:60,inner_corner_radius:60,end_fillet:25}],['full-gap',{gaps:[gap(50,100)]}]];
const goldens={source_sha256:sha256,width:960,height:540,tolerance:1e-9,coverage:{sample:'native pixel centers',alpha:'round(clamp(0.5-distance/2)*245)',note:'Original math at full resolution; intentionally excludes mockup half-resolution bilinear scaling and labels.'},cases:[]};
for(const [name,overrides]of cases){const config={...base,...overrides};api.configure(config);const F=api.frame();const samples=[];for(let y=.5;y<540;y+=9)for(let x=.5;x<960;x+=9)samples.push([x,y,api.fld(x,y,F)]);for(let y=.5;y<540;y+=3)for(const x of [.5,7.5,13.5,25.5,26.5,38.5,50.5,909.5,921.5,933.5,934.5,946.5,952.5,959.5])samples.push([x,y,api.fld(x,y,F)]);for(let x=.5;x<960;x+=3)for(const y of [.5,7.5,13.5,25.5,26.5,38.5,50.5,489.5,501.5,513.5,514.5,526.5,532.5,539.5])samples.push([x,y,api.fld(x,y,F)]);goldens.cases.push({name,config,intervals:api.borderIntervals(),fillet_cap:F.k,samples});writePng(path.join(out,name+'.png'),960,540,render(api));}
fs.writeFileSync(path.join(out,'goldens.json'),JSON.stringify(goldens));
console.log(JSON.stringify({source_sha256:sha256,cases:goldens.cases.length,samples:goldens.cases.reduce((n,c)=>n+c.samples.length,0),directory:out}));
