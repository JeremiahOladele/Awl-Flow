// Eight bounded native/reference cases, not a new oracle or certification run.
const fs=require('node:fs'),path=require('node:path'),cp=require('node:child_process'),crypto=require('node:crypto');
const root=path.resolve(__dirname,'..'),binary=path.join(root,'target/release/Awl-Rust-Dev.exe');
const out=process.env.AWL_B3_OUTPUT_ROOT?path.resolve(process.env.AWL_B3_OUTPUT_ROOT):path.join(root,'docs/evidence/b3/visual/matrix');fs.mkdirSync(out,{recursive:true});
const goldens=JSON.parse(fs.readFileSync(path.join(root,'docs/evidence/b3/geometry/goldens.json')));
const selected=new Set((process.env.AWL_B3_CASES||'').split(',').filter(Boolean));
const cases=goldens.cases.slice(0,8).filter(c=>selected.size===0||selected.has(c.name));
const identity={binary_sha256:crypto.createHash('sha256').update(fs.readFileSync(binary)).digest('hex'),source_sha256:goldens.source_sha256,selection:'all four edges: attached96 and pushed120; labels empty; existing original-script frame/fld and comparator gates',cases:[]};
for(const c of cases){
 const dpi=c.name.endsWith('-pushed')?120:96,scale=dpi/96,name=c.name+'-'+dpi,dir=path.join(out,name);fs.mkdirSync(dir,{recursive:true});
 const s=c.sections[0],depth=s.current_depth??s.depth;
 const config='schema_version = 2\n[frame]\n[theme]\nframe_color = "#18252D"\n[[section]]\nid = "'+s.id+'"\ncoordinate_space = "perimeter"\nfrom_pct = '+s.p[0]+'\nto_pct = '+s.p[1]+'\ndepth = '+depth+'\ncorner_radius = 20\nlabel = ""\n';
 fs.writeFileSync(path.join(dir,'config.toml'),config);
 const windows=[{creation_id:1,...c.window}];fs.writeFileSync(path.join(dir,'windows.json'),JSON.stringify(windows));
 const args=['--config',path.join(dir,'config.toml'),'--window-fixture',path.join(dir,'windows.json'),'--export',path.join(dir,'native.bgra'),'--width',String(960*scale),'--height',String(540*scale),'--dpi',String(dpi),'--log',path.join(dir,'export.log')];
 if(process.env.AWL_B3_GPU_EXPORT==='1')args.push('--gpu-export');
 const native=cp.spawnSync(binary,args,{cwd:root,encoding:'utf8',windowsHide:true});if(native.status!==0)throw Error('Native export failed '+name+': '+native.stderr);
 const compared=cp.spawnSync(process.execPath,[path.join(__dirname,'b3-compare.js'),'--raw',path.join(dir,'native.bgra'),'--case',c.name,'--dpi',String(dpi),'--out',dir],{cwd:root,encoding:'utf8',windowsHide:true,maxBuffer:8*1024*1024});
 fs.writeFileSync(path.join(dir,'comparison.log'),compared.stdout+'\n'+compared.stderr);
 if(!fs.existsSync(path.join(dir,'metrics.json')))throw Error('Comparison failed '+name+': '+compared.stderr);
 const m=JSON.parse(fs.readFileSync(path.join(dir,'metrics.json')));identity.cases.push({name,pass:m.pass});console.log(name+': '+(m.pass?'PASS':'FAIL'));
}
const runName=selected.size===0?'run.json':'run-'+[...selected].join('_')+'.json';
fs.writeFileSync(path.join(out,runName),JSON.stringify(identity,null,2)+'\n');
