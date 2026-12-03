// Reproducible scalar audit for all original B2 fixture identities, separately
// labeled guard policy. No images or supersampled coverage generated here.
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto');
const guarded=require('./b2-reference-plus-guard');
const hash=f=>crypto.createHash('sha256').update(fs.readFileSync(f)).digest('hex');
const originalGoldens=path.join(__dirname,'../docs/evidence/b2/geometry/goldens.json');
const source=JSON.parse(fs.readFileSync(originalGoldens));
const points=[];for(const t of [0,.125,.5,1,8,18,26,38,90,140,270,300,318,328,350,400,420,438,450,462,480,498,500,514,522,532,539,539.5,539.875,540,600,620,640,660,700,900,922,934,942,952,959,959.5,959.875,960]){
 if(t<=960)for(const y of [.125,.5,539.5,539.875])points.push([t,y]);
 if(t<=540)for(const x of [.125,.5,959.5,959.875])points.push([x,t]);
}
points.push([480,270]);
const api=guarded.reference().api;
const cases=source.cases.map(c=>{api.configure(c.config);const F=api.frame();return {name:c.name,config:c.config,samples:points.map(([x,y])=>[x,y,api.sample(x,y,F)]),weights:points.map(([x,y])=>[x,y,...api.guard_weights(x,y)])};});
const result={source_sha256:source.source_sha256,original_goldens_sha256:hash(originalGoldens),adapter_sha256:hash(path.join(__dirname,'b2-reference-plus-guard.js')),policy:guarded.POLICY,width:960,height:540,tolerance:source.tolerance,coverage:'NOT GENERATED; comparator retains original 8x8',cases};
const out=process.argv[2]||path.join(__dirname,'../docs/evidence/b2/geometry/guard-goldens.json');
fs.writeFileSync(out,JSON.stringify(result));console.log(JSON.stringify({out,cases:cases.length,samples:cases.reduce((n,c)=>n+c.samples.length,0),sha256:hash(out)}));
