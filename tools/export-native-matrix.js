// Native-only preparation. No reference integration, desktop captures or overlays.
'use strict';
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto');
const {spawn}=require('node:child_process');
const args=Object.fromEntries(process.argv.slice(2).reduce((a,v,i,all)=>i%2?a:(a.push([v.replace(/^--/,''),all[i+1]]),a),[]));
if(!args.exe||!args.out)throw Error('Required --exe frozen-native-executable --out new-output-directory');
const exe=path.resolve(args.exe),out=path.resolve(args.out),sha=b=>crypto.createHash('sha256').update(b).digest('hex');
if(fs.existsSync(path.join(out,'identity.json')))throw Error('Refusing to overwrite existing native evidence');
const jobs=[];
for(const phase of ['b1','b2']){
 const g=JSON.parse(fs.readFileSync(`docs/evidence/${phase}/geometry/goldens.json`));
 for(const c of g.cases)for(const dpi of [96,120,144,192]){
  const config=path.resolve(`docs/evidence/${phase}/visual/configs/${c.name}.toml`);
  if(!fs.existsSync(config))throw Error('Missing frozen configuration: '+config);
  const extra=phase==='b2'?['--window-fixture',path.resolve(`docs/evidence/b2/visual/configs/${c.name}.windows.json`),'--opaque-fixture',path.resolve(`docs/evidence/b2/visual/configs/${c.name}.opaque.json`)]:[];
  jobs.push({id:`${phase}/${c.name}/${dpi}`,phase,name:c.name,dpi,config,extra});
 }
}
if(jobs.length!==136||new Set(jobs.map(j=>j.id)).size!==136)throw Error('Expected all52 B1 plus84 B2 native exports');
fs.mkdirSync(out,{recursive:true});
const identity={utc:new Date().toISOString(),binary:exe,binary_sha256:sha(fs.readFileSync(exe)),scope:'All136 native-only offscreen exports. No new reference integration or visual PASS.',sources:{},cases:jobs.map(({extra,...j})=>({...j,config_sha256:sha(fs.readFileSync(j.config))}))};
for(const f of ['apps/awl/src/main.rs','crates/core/src/lib.rs','crates/config/src/lib.rs','crates/render/src/lib.rs','crates/platform/src/lib.rs','Cargo.lock'])identity.sources[f]=sha(fs.readFileSync(f));
fs.writeFileSync(path.join(out,'identity.json'),JSON.stringify(identity,null,2));
async function main(){const results=[];for(const j of jobs){
 if(sha(fs.readFileSync(exe))!==identity.binary_sha256)throw Error('Frozen binary changed');
 const dir=path.join(out,j.phase,`${j.name}-${j.dpi}`);fs.mkdirSync(dir,{recursive:true});
 const argv=['--export',path.join(dir,'native.bgra'),'--config',j.config,...j.extra,'--width',String(960*j.dpi/96),'--height',String(540*j.dpi/96),'--dpi',String(j.dpi),'--log',path.join(dir,'export.log')];
 fs.writeFileSync(path.join(dir,'command.json'),JSON.stringify({exe,argv},null,2));
 const r=await new Promise((resolve,reject)=>{const p=spawn(exe,argv,{windowsHide:true});let stdout='',stderr='';p.stdout.on('data',b=>stdout+=b);p.stderr.on('data',b=>stderr+=b);p.on('error',reject);p.on('close',code=>resolve({code,stdout,stderr}));});
 fs.writeFileSync(path.join(dir,'result.json'),JSON.stringify(r,null,2));
 if(r.code!==0)throw Error('Native export failed '+j.id);
 const raw=fs.readFileSync(path.join(dir,'native.bgra')),contours=fs.readFileSync(path.join(dir,'native.contours.json'));
 if(raw.length!==(960*j.dpi/96)*(540*j.dpi/96)*4)throw Error('Incomplete readback '+j.id);
 results.push({id:j.id,raw_sha256:sha(raw),contours_sha256:sha(contours)});
 fs.writeFileSync(path.join(out,'exports.json'),JSON.stringify(results,null,2));
 console.log(JSON.stringify({exported:results.length,total:136,id:j.id}));
}fs.writeFileSync(path.join(out,'export-summary.json'),JSON.stringify({cases:results.length,expected:136,native_exports_complete:results.length===136,binary_sha256:identity.binary_sha256,visual_comparisons:'NOT RUN'},null,2));}
main().catch(e=>{console.error(e.stack);process.exitCode=1;});
