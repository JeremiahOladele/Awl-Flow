// Bounded owner closeout: saved15failures +8regression controls; ordinary8x8 only.
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),{spawn}=require('node:child_process');
const argv=Object.fromEntries(process.argv.slice(2).reduce((r,v,i,a)=>i%2?r:(r.push([v.replace(/^--/,''),a[i+1]]),r),[]));
if(!argv.exe||!argv.out)throw Error('--exe FROZEN_EXE --out NEW_DIRECTORY required');
const exe=path.resolve(argv.exe),out=path.resolve(argv.out),sha=p=>crypto.createHash('sha256').update(fs.readFileSync(p)).digest('hex');
if(fs.existsSync(out))throw Error('Never overwrite saved evidence');
fs.mkdirSync(out,{recursive:true});
const old=path.resolve('docs/evidence/b2/visual/raster2x-final');
const failures=fs.readdirSync(old).filter(n=>fs.existsSync(path.join(old,n,'metrics.json'))).map(n=>({dir:n,m:JSON.parse(fs.readFileSync(path.join(old,n,'metrics.json')))})).filter(x=>!x.m.pass);
if(failures.length!==15)throw Error('Expected all original15FAILs');
const jobs=failures.map(({m,dir})=>({name:m.fixture,dpi:m.dpi,original:dir,original_metrics_sha256:sha(path.join(old,dir,'metrics.json'))}));
for(const name of ['top-bite','right-bite','bottom-bite','left-bite','top-left-corner','workarea-maximized','full-monitor-maximized','no-windows'])if(!jobs.some(j=>j.name===name&&j.dpi===96))jobs.push({name,dpi:96,control:true});
const identity={scope:'Original reference PLUS owner-approved straight-edge guard; unchanged8x8coverage and all product thresholds; not convergence certification',binary:exe,binary_sha256:sha(exe),cases:jobs,sources:{}};
for(const f of ['apps/awl/src/main.rs','crates/core/src/lib.rs','crates/render/src/lib.rs','tools/b2-reference.js','tools/b2-reference-plus-guard.js','tools/b2-compare-tiled.js','tools/b2-compare-plus-guard.js','tools/b2-boundary-classifier.js'])identity.sources[f]=sha(f);
fs.writeFileSync(path.join(out,'identity.json'),JSON.stringify(identity,null,2));
const run=(file,args)=>new Promise((resolve,reject)=>{const p=spawn(file,args,{windowsHide:true});let stdout='',stderr='';p.stdout.on('data',v=>stdout+=v);p.stderr.on('data',v=>stderr+=v);p.on('error',reject);p.on('close',code=>resolve({code,stdout,stderr}));});
async function main(){
 for(const j of jobs){j.dir=path.join(out,`${j.name}-${j.dpi}`);fs.mkdirSync(j.dir);j.raw=path.join(j.dir,'native.bgra');const c=path.resolve('docs/evidence/b2/visual/configs'),args=['--export',j.raw,'--config',path.join(c,j.name+'.toml'),'--window-fixture',path.join(c,j.name+'.windows.json'),'--opaque-fixture',path.join(c,j.name+'.opaque.json'),'--width',String(960*j.dpi/96),'--height',String(540*j.dpi/96),'--dpi',String(j.dpi),'--log',path.join(j.dir,'export.log')];
  if(sha(exe)!==identity.binary_sha256)throw Error('Frozen executable changed');fs.writeFileSync(path.join(j.dir,'command.json'),JSON.stringify({exe,args},null,2));const r=await run(exe,args);fs.writeFileSync(path.join(j.dir,'export-result.json'),JSON.stringify(r,null,2));if(r.code!==0)throw Error('Native export failed: '+j.name);console.log(JSON.stringify({exported:j.name,dpi:j.dpi}));}
 let cursor=0;const results=[];
 async function worker(){while(cursor<jobs.length){const j=jobs[cursor++],r=await run(process.execPath,[path.resolve('tools/b2-compare-plus-guard.js'),'--raw',j.raw,'--case',j.name,'--dpi',String(j.dpi),'--out',j.dir]);fs.writeFileSync(path.join(j.dir,'compare-result.json'),JSON.stringify(r,null,2));let m=null;try{m=JSON.parse(fs.readFileSync(path.join(j.dir,'metrics.json')));}catch{}
 const row={name:j.name,dpi:j.dpi,original_fail:!!j.original,control:!!j.control,status:m?(r.code===0&&m.pass?'PASS':'FAIL'):'OPERATIONAL_FAIL',iou:m?.iou,contour_max_px:m?.contour_max_px,contour_p99_px:m?.contour_p99_px,alpha_mae:m?.alpha_mae,boundary_alpha_mae:m?.boundary_alpha_mae,topology_pass:m?.topology_pass,raw_sha256:sha(j.raw),metrics_sha256:m?sha(path.join(j.dir,'metrics.json')):null};results.push(row);fs.writeFileSync(path.join(out,'summary.json'),JSON.stringify({expected:jobs.length,completed:results.length,results},null,2));console.log(JSON.stringify(row));}}
 await Promise.all([worker(),worker()]);
 for(const j of jobs.filter(j=>j.original))if(sha(path.join(old,j.original,'metrics.json'))!==j.original_metrics_sha256)throw Error('Original failed metric changed');
 fs.writeFileSync(path.join(out,'complete.json'),JSON.stringify({expected:jobs.length,completed:results.length,original15_preserved:true,pass:results.every(r=>r.status==='PASS'),binary_sha256:identity.binary_sha256},null,2));
}
main().catch(e=>{console.error(e.stack);process.exitCode=1;});
