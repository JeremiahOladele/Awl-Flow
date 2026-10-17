// One-worker diagnostic only. Existing native offscreen CLI, generated shapes, no desktop captures.
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),{spawn}=require('node:child_process');
const {reference,fixtures,writePng}=require('./b2-reference');
const exe=path.resolve(process.argv[2]||'target/b2-aa-probe/Awl-Rust-Dev.exe'),out=path.resolve('docs/evidence/b2/visual/aa-probe');fs.mkdirSync(out,{recursive:true});
const binary_sha256=crypto.createHash('sha256').update(fs.readFileSync(exe)).digest('hex');
const {api}=reference();api.configure(fixtures().find(f=>f.name==='top-bite').config);const F=api.frame();
function run(argv){return new Promise((resolve,reject)=>{const p=spawn(exe,argv,{windowsHide:true});p.on('error',reject);p.on('close',code=>code===0?resolve():reject(Error('Native probe exit '+code)));});}
function referenceAlpha(x,y){const v=api.sample(x+.5,y+.5,F);if(Math.abs(v)>2)return v<0?255:0;let inside=0;for(let sy=0;sy<8;sy++)for(let sx=0;sx<8;sx++)inside+=api.sample(x+(sx+.5)/8,y+(sy+.5)/8,F)<0;return Math.round(inside/64*255);}
const coords=[[300,0],[288,8],[286,14],[283,22],[282,23],[278,25]];
async function main(){const results=[];for(const factor of [1,2,4]){
 const dir=path.join(out,factor+'x');fs.mkdirSync(dir,{recursive:true});const raw=path.join(dir,'hires.bgra');
 const argv=['--export',raw,'--config',path.resolve('docs/evidence/b2/visual/configs/top-bite.toml'),'--window-fixture',path.resolve('docs/evidence/b2/visual/configs/top-bite.windows.json'),'--opaque-fixture',path.resolve('docs/evidence/b2/visual/configs/top-bite.opaque.json'),'--width',String(960*factor),'--height',String(540*factor),'--dpi',String(96*factor),'--log',path.join(dir,'export.log')];
 fs.writeFileSync(path.join(dir,'command.json'),JSON.stringify({exe,argv,binary_sha256},null,2));await run(argv);const source=fs.readFileSync(raw),small=Buffer.alloc(960*540*4),area=factor*factor;
 for(let y=0;y<540;y++)for(let x=0;x<960;x++)for(let c=0;c<4;c++){let sum=0;for(let sy=0;sy<factor;sy++)for(let sx=0;sx<factor;sx++)sum+=source[(((y*factor+sy)*960*factor+x*factor+sx)*4)+c];small[(y*960+x)*4+c]=Math.round(sum/area);}
 fs.writeFileSync(path.join(dir,'downsampled.bgra'),small);
 const crops=[];for(const [name,x0,y0]of [['window-left',264,0],['window-right',624,0]]){
 let intersection=0,union=0,disputed=0,alphaTotal=0,bandTotal=0,bandCount=0,far=0;
 const rgba=new Uint8Array(72*72*4);for(let y=y0;y<y0+72;y++)for(let x=x0;x<x0+72;x++){
 const a=small[(y*960+x)*4+3],b=referenceAlpha(x,y),v=api.sample(x+.5,y+.5,F),ia=a>=128,ib=b>=128;union+=ia||ib;intersection+=ia&&ib;disputed+=ia!==ib;alphaTotal+=Math.abs(a-b);if(Math.abs(v)<=1){bandTotal+=Math.abs(a-b);bandCount++;}if(ia!==ib&&Math.abs(v)>1)far++;
 const i=((y-y0)*72+x-x0)*4,bg=(Math.floor(x/8)+Math.floor(y/8))%2?224:248;rgba[i]=Math.round(24*a/255+bg*(1-a/255));rgba[i+1]=Math.round(37*a/255+bg*(1-a/255));rgba[i+2]=Math.round(45*a/255+bg*(1-a/255));rgba[i+3]=255;}
 writePng(path.join(dir,name+'.png'),72,72,rgba);const iou=union?intersection/union:1,mae=alphaTotal/5184,boundary=bandCount?bandTotal/bandCount:0;
 crops.push({name,iou,disputed,union,alpha_mae:mae,boundary_alpha_mae:boundary,far_disputed:far,raster_crop_pass:iou>=.995&&mae<=2&&boundary<=16&&far===0});}
 const result={factor,binary_sha256,highres_physical:[960*factor,540*factor],highres_dpi:96*factor,source_bgra_bytes:source.length,downsample:'Exact arithmetic premultiplied BGRA box average, rounded once; diagnostic CPU operation only',probes:coords.map(([x,y])=>({x,y,alpha:small[(y*960+x)*4+3],reference8:referenceAlpha(x,y)})),crops};results.push(result);fs.writeFileSync(path.join(dir,'probe.json'),JSON.stringify(result,null,2));console.log(JSON.stringify(result));}
 fs.writeFileSync(path.join(out,'summary.json'),JSON.stringify(results,null,2));}
main().catch(e=>{console.error(e.stack);process.exitCode=1});
