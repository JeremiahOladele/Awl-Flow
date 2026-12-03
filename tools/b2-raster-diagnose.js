// Diagnostic only. Compare existing native coverage with independently sampled
// reference math and the exact physical polygon export, without rerendering.
const fs=require('node:fs'),path=require('node:path'),zlib=require('node:zlib');
const {reference}=require('./b2-reference');
const {boundaryClassifier}=require('./b2-boundary-classifier');
const root=process.argv[2]||'docs/evidence/b2/visual/raster2x-final';
const goldens=JSON.parse(fs.readFileSync('docs/evidence/b2/geometry/goldens.json'));
function pngAlpha(file){const b=fs.readFileSync(file),chunks=[];let w,h;for(let i=8;i<b.length;){const n=b.readUInt32BE(i),type=b.toString('ascii',i+4,i+8);if(type==='IHDR'){w=b.readUInt32BE(i+8);h=b.readUInt32BE(i+12);}if(type==='IDAT')chunks.push(b.subarray(i+8,i+8+n));i+=12+n;}const rows=zlib.inflateSync(Buffer.concat(chunks)),a=new Uint8Array(w*h);for(let y=0;y<h;y++){if(rows[y*(w*4+1)]!==0)throw Error('Expected reference writer filter 0');for(let x=0;x<w;x++)a[y*w+x]=rows[y*(w*4+1)+x*4+4];}return a;}
function clip(points,axis,v,lower){const out=[];for(let i=0;i<points.length;i++){const a=points[i],b=points[(i+1)%points.length],ia=lower?a[axis]>=v:a[axis]<=v,ib=lower?b[axis]>=v:b[axis]<=v;if(ia)out.push(a);if(ia!==ib){const t=(v-a[axis])/(b[axis]-a[axis]);out.push([a[0]+t*(b[0]-a[0]),a[1]+t*(b[1]-a[1])]);}}return out;}
function area(points){let a=0;for(let i=0;i<points.length;i++){const p=points[i],q=points[(i+1)%points.length];a+=p[0]*q[1]-q[0]*p[1];}return a/2;}
const reports=[];
for(const dir of fs.readdirSync(root)){const base=path.join(root,dir),file=path.join(base,'metrics.json');if(!fs.existsSync(file))continue;const m=JSON.parse(fs.readFileSync(file));if(m.pass)continue;
 const raw=fs.readFileSync(path.join(base,'native.bgra')),ra=pngAlpha(path.join(base,'reference-8x8.png')),geometry=JSON.parse(fs.readFileSync(path.join(base,'native.contours.json'))),parity=boundaryClassifier(geometry),{api}=reference(),fixture=goldens.cases.find(c=>c.name===m.fixture),scale=m.dpi/96;api.configure(fixture.config);const F=api.frame();
 const disagreements=[],pairs={},byrow={},bycolumn={},polygon8=new Uint8Array(ra.length);let pi=0,pu=0,pd=0,pmae=0;
 for(let y=0;y<m.height;y++)for(let x=0;x<m.width;x++){const p=y*m.width+x,n=raw[p*4+3],r=ra[p];let v=n;if((n>0&&n<255)||(r>0&&r<255)||((n>=128)!==(r>=128))){let hits=0;for(let sy=0;sy<8;sy++)for(let sx=0;sx<8;sx++)hits+=parity.occupied(x+(sx+.5)/8,y+(sy+.5)/8);v=Math.round(hits*255/64);}polygon8[p]=v;const a=v>=128,b=r>=128;if(a&&b)pi++;if(a||b)pu++;if(a!==b)pd++;pmae+=Math.abs(v-r);if((n>=128)!==(r>=128)){disagreements.push({x,y,native:n,reference8:r,polygon8:v});const k=n+','+r;pairs[k]=(pairs[k]||0)+1;byrow[y]=(byrow[y]||0)+1;bycolumn[x]=(bycolumn[x]||0)+1;}}
 // Preserve spatially distributed examples, including all unique coverage pairs.
 const selected=[],seen=new Set();for(const p of disagreements){const k=p.native+','+p.reference8;if(!seen.has(k)){seen.add(k);selected.push(p);}}for(let i=0;i<8&&disagreements.length;i++)selected.push(disagreements[Math.floor(i*disagreements.length/8)]);
 const unique=[...new Map(selected.map(p=>[p.x+','+p.y,p])).values()].slice(0,30);
 const loops=geometry.polygons.map(p=>({p,x0:Math.min(...p.map(v=>v[0])),x1:Math.max(...p.map(v=>v[0])),y0:Math.min(...p.map(v=>v[1])),y1:Math.max(...p.map(v=>v[1]))}));
 for(const p of unique){let exact=0;for(const l of loops){if(l.x1<=p.x||l.x0>=p.x+1||l.y1<=p.y||l.y0>=p.y+1)continue;let q=l.p;for(const [axis,v,lower]of[[0,p.x,true],[0,p.x+1,false],[1,p.y,true],[1,p.y+1,false]])q=clip(q,axis,v,lower);exact+=Math.abs(area(q));}p.polygon_clipped_area_alpha=exact*255;
  const n=128;let referenceCount=0,polygonCount=0;for(let sy=0;sy<n;sy++)for(let sx=0;sx<n;sx++){const x=p.x+(sx+.5)/n,y=p.y+(sy+.5)/n;referenceCount+=api.fld(x/scale,y/scale,F)<0;polygonCount+=parity.occupied(x,y);}p.reference128_alpha=referenceCount/(n*n)*255;p.polygon128_alpha=polygonCount/(n*n)*255;p.reference_center_field=api.fld((p.x+.5)/scale,(p.y+.5)/scale,F)*scale;
 }
 const top=o=>Object.entries(o).sort((a,b)=>b[1]-a[1]).slice(0,12);
 const crops=m.crops.map(c=>{let i=0,u=0,d=0;for(let y=c.y;y<c.y+c.height;y++)for(let x=c.x;x<c.x+c.width;x++){const p=y*m.width+x,a=polygon8[p]>=128,b=ra[p]>=128;if(a&&b)i++;if(a||b)u++;if(a!==b)d++;}return {name:c.name,iou:u?i/u:1,disputed:d};});
 reports.push({fixture:m.fixture,dpi:m.dpi,disputed:disagreements.length,polygon8_prediction:{iou:pu?pi/pu:1,disputed:pd,alpha_mae:pmae/ra.length,crops,note:'Exact exported polygon parity sampled at original 8x8 pixel-center positions; interior native0/255 reused only where reference also0/255 and masks agree. Test-only prediction, not native renderer evidence.'},native_topology:m.native_topology,reference_topology:m.reference_topology,coverage_pairs:top(pairs),rows:top(byrow),columns:top(bycolumn),samples:unique,area_note:'Sum absolute clipped loop area; independently checked by alternate-fill 128x128 sampling at every sample. Nested loops could invalidate absolute sum, so parity value is retained.'});
 console.log(dir,disagreements.length,unique.length);
}
fs.writeFileSync(path.join(root,'failure-diagnosis.json'),JSON.stringify(reports,null,2)+'\n');
