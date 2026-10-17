// Node-only generated, nonpersonal B2 shapes. Does not query/capture any OS window.
const fs=require('node:fs'),path=require('node:path');
const {reference,fixtures,render,writePng}=require('./b2-reference');
const out=path.resolve(__dirname,'../docs/evidence/b2/geometry');fs.mkdirSync(out,{recursive:true});
const {api,sha256}=reference();const cases=fixtures();
const result={source_sha256:sha256,width:960,height:540,tolerance:1e-9,policy:'Original single-window fld parity with defaults; original sd/smin/smax recomposed in stable creation order for multi-window/configurable-window generalization. Raw full-monitor coverage explicitly suppresses field to1e9 as approved native safety policy.',cases:[]};
let originalMax=0,originalCount=0;
for(const c of cases){api.configure(c.config);const F=api.frame(),samples=[];
 const sample=(x,y)=>{const expected=api.sample(x,y,F);samples.push([x,y,expected]);
  if(c.config.windows.length===1&&!api.full_cover()&&!c.config.opaque_rects?.length&&c.config.window_spec.margin===14&&c.config.window_spec.smoothing===12&&c.config.window_spec.corner_radius===18){const error=Math.abs(expected-api.original(x,y,F));originalMax=Math.max(originalMax,error);originalCount++;if(error>1e-9)throw Error('Generalization disagrees with original one-window fld');}}
 for(let y=.5;y<540;y+=9)for(let x=.5;x<960;x+=9)sample(x,y);
 for(let y=.5;y<540;y+=3)for(const x of [.5,7.5,13.5,25.5,26.5,38.5,50.5,909.5,921.5,933.5,934.5,946.5,952.5,959.5])sample(x,y);
 for(let x=.5;x<960;x+=3)for(const y of [.5,7.5,13.5,25.5,26.5,38.5,50.5,489.5,501.5,513.5,514.5,526.5,532.5,539.5])sample(x,y);
 for(const w of c.config.windows)for(const x of [w.x0-14,w.x0,w.x0+18,w.x1-18,w.x1,w.x1+14])for(const y of [w.y0-14,w.y0,w.y0+18,w.y1-18,w.y1,w.y1+14])if(x>=0&&x<=960&&y>=0&&y<=540)for(const epsilon of [-1e-4,0,1e-4])sample(x+epsilon,y);
 for(const [x,y]of [[0,0],[960,0],[960,540],[0,540],[480,0],[960,270],[480,540],[0,270]])sample(x,y);
 result.cases.push({...c,full_cover_suppressed:api.full_cover(),opaque_exclusion_policy:!!c.config.opaque_rects?.length,intervals:api.borderIntervals(),samples});
 if(process.argv.includes('--png')){const img=render(api);writePng(path.join(out,c.name+'.png'),img.w,img.h,img.rgba);}
}
fs.writeFileSync(path.join(out,'goldens.json'),JSON.stringify(result));
const summary={cases:result.cases.length,samples:result.cases.reduce((n,c)=>n+c.samples.length,0),original_single_window_samples:originalCount,original_single_window_max_error:originalMax,source_sha256:sha256};
fs.writeFileSync(path.join(out,'generator-summary.json'),JSON.stringify(summary,null,2));console.log(JSON.stringify(summary));
