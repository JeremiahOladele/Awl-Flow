'use strict';
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),{performance}=require('node:perf_hooks');
const {integratePixel}=require('./converged-reference-engine'),{buildProof}=require('./converged-reference-proof'),I=require('./converged-reference-interval');
const out=path.join(__dirname,'../docs/evidence/b2/visual'),planFile=path.join(out,'convergence-fixed-benchmark-plan.json');
const plan={version:1,scope:'Fixed synthetic/reference-math benchmark only; no native buffers, no case comparison',cases:[{name:'analytic-quarter-circle',pixel:{x0:0,y0:0,x1:1,y1:1}},{name:'source-straight-half-125pct',pixel:{x0:125,y0:32,x1:126,y1:33},scale:1.25},{name:'source-smooth-corner-96pct',pixel:{x0:32.5,y0:32.5,x1:33.5,y1:33.5},scale:1}]};
const encoded=JSON.stringify(plan,null,2)+'\n';
if(process.argv.includes('--freeze-plan')){if(fs.existsSync(planFile)&&fs.readFileSync(planFile,'utf8')!==encoded)throw Error('Fixed benchmark plan already differs');fs.writeFileSync(planFile,encoded);console.log(crypto.createHash('sha256').update(encoded).digest('hex'));process.exit();}
if(!fs.existsSync(planFile)||fs.readFileSync(planFile,'utf8')!==encoded)throw Error('Freeze plan in separate invocation before benchmarking');
const outputIndex=process.argv.indexOf('--out');
if(outputIndex<0||!process.argv[outputIndex+1])throw Error('Use --out NEW_RESULT_FILE; preserved benchmark results must not be overwritten');
const resultFile=path.resolve(process.argv[outputIndex+1]);
fs.mkdirSync(path.dirname(resultFile),{recursive:true});
fs.writeFileSync(resultFile,'{}\n',{flag:'wx'});
const results=[];
for(const c of plan.cases){let proof;if(c.name==='analytic-quarter-circle')proof={point:(x,y)=>Math.sqrt(x*x+y*y)-1,bounds:b=>I.sub(I.sqrt(I.add(I.square({lo:b.x0,hi:b.x1}),I.square({lo:b.y0,hi:b.y1}))),I.exact(1))};else {const {api}=require('./reference-renderer').reference(),config={thickness:26,inner_corner_radius:28,end_fillet:20,gaps:[]};api.configure(config);proof=buildProof({api,config,scale:c.scale,kind:'b1'});}const start=performance.now();const result=integratePixel({pixel:c.pixel,proof});results.push({...c,...result,elapsed_ms:performance.now()-start});fs.writeFileSync(resultFile,JSON.stringify({plan_sha256:crypto.createHash('sha256').update(encoded).digest('hex'),note:'Per-pixel timing only; not extrapolated to a completed all-case run',results},null,2));console.log(JSON.stringify({case:c.name,status:result.status,evaluations:result.evaluations,elapsed_ms:results.at(-1).elapsed_ms}));}
