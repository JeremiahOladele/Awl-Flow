// B2 generated offscreen shape tests only; launches no overlay and captures no desktop.
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),{spawn}=require('node:child_process');
const args=Object.fromEntries(process.argv.slice(2).reduce((a,v,i,all)=>i%2?a:(a.push([v.replace(/^--/,''),all[i+1]]),a),[]));
if(!args.exe)throw Error('Pass --exe approved frozen B2 native development executable');
const exe=path.resolve(args.exe),out=path.resolve(args.out||'docs/evidence/b2/visual/verified');
const workers=Math.max(1,Math.min(2,Number(args.workers||1)));const hash=crypto.createHash('sha256').update(fs.readFileSync(exe)).digest('hex');
function sha(file){return crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex');}
const comparisonIdentity={binary_sha256:hash,goldens_sha256:sha('docs/evidence/b2/geometry/goldens.json'),comparator_sha256:sha('tools/b2-compare-tiled.js'),boundary_classifier_sha256:sha('tools/b2-boundary-classifier.js'),reference_adapter_sha256:sha('tools/b2-reference.js'),reference_renderer_sha256:sha('tools/reference-renderer.js')};
const golden=JSON.parse(fs.readFileSync(path.resolve('docs/evidence/b2/geometry/goldens.json'))),configs=path.resolve('docs/evidence/b2/visual/configs');
fs.mkdirSync(out,{recursive:true});
if(args['compare-only']==='true'){const identity=JSON.parse(fs.readFileSync(path.join(out,'identity.json')));if(identity.binary_sha256!==hash||identity.source_sha256!==golden.source_sha256)throw Error('Resume identity differs from frozen exports');}
else fs.writeFileSync(path.join(out,'identity.json'),JSON.stringify({binary:exe,binary_sha256:hash,source_sha256:golden.source_sha256,utc:new Date().toISOString(),workers,scope:'Native diagnostic offscreen exports of generated rectangles only; no HWND tracking/input/desktop captures'},null,2));
function run(file,argv){return new Promise((resolve,reject)=>{const child=spawn(file,argv,{windowsHide:true});let stdout='',stderr='';child.stdout.on('data',b=>stdout+=b);child.stderr.on('data',b=>stderr+=b);child.on('error',reject);child.on('close',code=>resolve({code,stdout,stderr}));});}
async function main(){const jobs=[];for(const fixture of golden.cases)for(const dpi of [96,120,144,192]){
 const dir=path.join(out,fixture.name+'-'+dpi);fs.mkdirSync(dir,{recursive:true});
 const raw=path.join(dir,'native.bgra'),scale=dpi/96;
 const argv=['--export',raw,'--config',path.join(configs,fixture.name+'.toml'),'--window-fixture',path.join(configs,fixture.name+'.windows.json'),'--opaque-fixture',path.join(configs,fixture.name+'.opaque.json'),'--width',String(960*scale),'--height',String(540*scale),'--dpi',String(dpi),'--log',path.join(dir,'export.log')];
 fs.writeFileSync(path.join(dir,'command.json'),JSON.stringify({exe,argv},null,2));
 if(crypto.createHash('sha256').update(fs.readFileSync(exe)).digest('hex')!==hash)throw Error('Approved binary changed during export batch');
 if(args['compare-only']==='true'){if(!fs.existsSync(raw)||!fs.existsSync(raw.replace(/\.bgra$/,'.contours.json')))throw Error('Missing preserved native exports');}
 else {const exportResult=await run(exe,argv);fs.writeFileSync(path.join(dir,'export-result.json'),JSON.stringify(exportResult,null,2));
 if(exportResult.code!==0)throw Error('Native export failed: '+fixture.name+' '+dpi+'; retain log');}
 jobs.push({fixture:fixture.name,dpi,dir,raw});
 console.log(JSON.stringify({exported:jobs.length,fixture:fixture.name,dpi}));
 }
 if(args['exports-only']==='true'){fs.writeFileSync(path.join(out,'export-summary.json'),JSON.stringify({cases:jobs.length,binary_sha256:hash,comparisons:'NOT STARTED'},null,2));return;}
 let cursor=0;const results=[];
 async function worker(){while(cursor<jobs.length){const job=jobs[cursor++],metricsPath=path.join(job.dir,'metrics.json'),receiptPath=path.join(job.dir,'comparison-receipt.json');
 const fingerprint={...comparisonIdentity,fixture:job.fixture,dpi:job.dpi,raw_sha256:sha(job.raw),contours_sha256:sha(job.raw.replace(/\.bgra$/,'.contours.json'))};let metrics=null,r=null,reused=false;
 if(args.resume==='true')try{const receipt=JSON.parse(fs.readFileSync(receiptPath));if(JSON.stringify(receipt.fingerprint)===JSON.stringify(fingerprint)&&receipt.metrics_sha256===sha(metricsPath)){metrics=JSON.parse(fs.readFileSync(metricsPath));if(metrics.fixture===job.fixture&&metrics.dpi===job.dpi&&metrics.source_sha256===golden.source_sha256&&typeof metrics.pass==='boolean'){r={code:receipt.exit};reused=true;}}}catch{}
 if(!reused){r=await run(process.execPath,[path.resolve('tools/b2-compare-tiled.js'),'--raw',job.raw,'--case',job.fixture,'--dpi',String(job.dpi),'--out',job.dir]);fs.writeFileSync(path.join(job.dir,'comparison-output.json'),r.stdout);fs.writeFileSync(path.join(job.dir,'comparison-stderr.txt'),r.stderr);try{metrics=JSON.parse(fs.readFileSync(metricsPath));if(metrics.fixture===job.fixture&&metrics.dpi===job.dpi&&metrics.source_sha256===golden.source_sha256)fs.writeFileSync(receiptPath,JSON.stringify({fingerprint,metrics_sha256:sha(metricsPath),exit:r.code,utc:new Date().toISOString()},null,2));}catch{}}
 results.push({Fixture:job.fixture,DPI:job.dpi,PASS:r.code===0&&metrics?.pass===true,Exit:r.code,ContourMax:metrics?.contour_max_px,ContourP99:metrics?.contour_p99_px,IoU:metrics?.iou,AlphaMAE:metrics?.alpha_mae,Path:job.dir});fs.writeFileSync(path.join(out,'summary.json'),JSON.stringify(results,null,2));console.log(JSON.stringify({compared:results.length,total:jobs.length,fixture:job.fixture,dpi:job.dpi,pass:results.at(-1).PASS,reused}));}}
 await Promise.all(Array.from({length:workers},worker));results.sort((a,b)=>a.Fixture.localeCompare(b.Fixture)||a.DPI-b.DPI);fs.writeFileSync(path.join(out,'summary.json'),JSON.stringify(results,null,2));
 const summary={cases:results.length,expected:golden.cases.length*4,pass:results.length===golden.cases.length*4&&results.every(r=>r.PASS),binary_sha256:hash};fs.writeFileSync(path.join(out,'batch-summary.json'),JSON.stringify(summary,null,2));console.log(JSON.stringify(summary));if(!summary.pass)process.exitCode=1;
}
main().catch(e=>{console.error(e.stack);process.exitCode=1;});
