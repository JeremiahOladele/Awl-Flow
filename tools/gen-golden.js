// Node-only B1 oracle. Original mockup script runs in a VM with inert DOM/RAF.
const fs=require('node:fs');const path=require('node:path');
const {reference,render,writePng}=require('./reference-renderer');
const out=path.resolve(__dirname,'../docs/evidence/b1/geometry');fs.mkdirSync(out,{recursive:true});
const {api,sha256}=reference();
const base={thickness:26,inner_corner_radius:28,end_fillet:20,border_box_corner_radius:14,gaps:[]};
const gap=(center_pct,width_pct)=>({center_pct,width_pct});
const cases=[['full',{}],['one-gap',{gaps:[gap(16,6)]}],['right-middle-gap',{gaps:[gap(40,6)]}],['three-gaps',{gaps:[gap(25,6),gap(58,6),gap(88,6)]}],['top-right-corner',{gaps:[gap(32,6)]}],['bottom-right-corner',{gaps:[gap(50,6)]}],['bottom-left-corner',{gaps:[gap(82,6)]}],['origin-wrap',{gaps:[gap(0,6)]}],['overlapping-gaps',{gaps:[gap(20,8),gap(23,8)]}],['fillet-cap',{thickness:8,end_fillet:100}],['hard-union',{inner_corner_radius:0,end_fillet:0}],['wide-border',{thickness:60,inner_corner_radius:60,end_fillet:25}],['full-gap',{gaps:[gap(50,100)]}]];
const goldens={source_sha256:sha256,width:960,height:540,tolerance:1e-9,coverage:{sample:'native pixel centers',alpha:'round(clamp(0.5-distance/2)*245)',note:'Original math at full resolution; intentionally excludes mockup half-resolution bilinear scaling and labels.'},cases:[]};
for(const [name,overrides]of cases){const config={...base,...overrides};api.configure(config);const F=api.frame();const samples=[];for(let y=.5;y<540;y+=9)for(let x=.5;x<960;x+=9)samples.push([x,y,api.fld(x,y,F)]);for(let y=.5;y<540;y+=3)for(const x of [.5,7.5,13.5,25.5,26.5,38.5,50.5,909.5,921.5,933.5,934.5,946.5,952.5,959.5])samples.push([x,y,api.fld(x,y,F)]);for(let x=.5;x<960;x+=3)for(const y of [.5,7.5,13.5,25.5,26.5,38.5,50.5,489.5,501.5,513.5,514.5,526.5,532.5,539.5])samples.push([x,y,api.fld(x,y,F)]);goldens.cases.push({name,config,intervals:api.borderIntervals(),fillet_cap:F.k,samples});writePng(path.join(out,name+'.png'),960,540,render(api));}
fs.writeFileSync(path.join(out,'goldens.json'),JSON.stringify(goldens));
console.log(JSON.stringify({source_sha256:sha256,cases:goldens.cases.length,samples:goldens.cases.reduce((n,c)=>n+c.samples.length,0),directory:out}));
