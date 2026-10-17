// Independent B2 visual check: real D2D BGRA readback vs the pinned HTML math.
// No production distance-field implementation is copied here.
const fs=require('node:fs'), path=require('node:path');
const {reference,writePng}=require('./b2-reference');
const args=Object.fromEntries(process.argv.slice(2).reduce((a,v,i,all)=>i%2?a:(a.push([v.replace(/^--/,''),all[i+1]]),a),[]));
const goldens=JSON.parse(fs.readFileSync(path.join(__dirname,'../docs/evidence/b2/geometry/goldens.json')));
if(args.fixtures){fs.mkdirSync(args.fixtures,{recursive:true});for(const c of goldens.cases){const s=c.config;fs.writeFileSync(path.join(args.fixtures,c.name+'.toml'),`schema_version = 2\n[frame]\nborder_thickness = ${s.thickness}\ninner_corner_radius = ${s.inner_corner_radius}\nend_fillet = ${s.end_fillet}\nborder_box_corner_radius = 14\nwindow_margin = ${s.window_spec.margin}\nwindow_smoothing = ${s.window_spec.smoothing}\nwindow_corner_radius = ${s.window_spec.corner_radius}\nyield_to_taskbar = true\n[theme]\nframe_color = "#18252D"\n`+s.gaps.map(g=>`\n[[gap]]\ncenter_pct = ${g.center_pct}\nwidth_pct = ${g.width_pct}\n`).join(''));fs.writeFileSync(path.join(args.fixtures,c.name+'.windows.json'),JSON.stringify(s.windows));fs.writeFileSync(path.join(args.fixtures,c.name+'.opaque.json'),JSON.stringify(s.opaque_rects||[]));}console.log('Wrote '+goldens.cases.length+' visual configurations and diagnostic window/opaque fixtures.');process.exit();}
if(!args.raw||!args.case||!args.out)throw Error('Required --raw FILE --case NAME --dpi DPI --out DIR (or --fixtures DIR)');
const fixture=goldens.cases.find(c=>c.name===args.case);if(!fixture)throw Error('Unknown fixture');
const scale=Number(args.dpi||96)/96,w=Math.round(960*scale),h=Math.round(540*scale);
const raw=fs.readFileSync(args.raw);if(raw.length!==w*h*4)throw Error(`Readback length ${raw.length}, expected ${w*h*4}`);
const {api,sha256}=reference();if(sha256!==goldens.source_sha256)throw Error('Reference source hash changed');api.configure(fixture.config);const F=api.frame();
// Conservative independent bound: each polynomial union can lower a minimum by
// at most k/4. Outside this edge band every border-box distance and screen-end
// distance is positive by more than two physical pixels. No sections participate in B2 fixtures. Window subtraction cannot add
// interior coverage, and opaque exclusion only removes it. Skipping this proven empty interior also checks
// actual readback there; unexpected native coverage remains a far discrepancy.
const emptyInteriorBand=fixture.config.thickness+F.B.length*fixture.config.inner_corner_radius/4+F.k/4+3/scale;
const native=new Uint8Array(raw.length),ref=new Uint8Array(raw.length),diff=new Uint8Array(raw.length),field=new Float32Array(w*h);
let absolute=0,bandAbsolute=0,bandCount=0,intersection=0,union=0,disputed=0,farDisputed=0;const farDisputes=[];
for(let y=0;y<h;y++)for(let x=0;x<w;x++){
 const p=y*w+x,i=p*4,px=(x+.5)/scale,py=(y+.5)/scale,deep=Math.min(px,py,960-px,540-py)>emptyInteriorBand,v=deep?1000000:api.fld(px,py,F)*scale;field[p]=v;
 let coverage=v<0?1:0;if(Math.abs(v)<=2){let inside=0;for(let sy=0;sy<8;sy++)for(let sx=0;sx<8;sx++)inside+=api.fld((x+(sx+.5)/8)/scale,(y+(sy+.5)/8)/scale,F)<0;coverage=inside/64;}
 const alpha=Math.round(coverage*255),actual=raw[i+3],delta=Math.abs(alpha-actual);absolute+=delta;if(Math.abs(v)<=1){bandAbsolute+=delta;bandCount++;}
 const a=actual>=128,b=alpha>=128;if(a||b)union++;if(a&&b)intersection++;if(a!==b){disputed++;if(Math.abs(v)>1){farDisputed++;if(farDisputes.length<256)farDisputes.push({x,y,field:v,native_alpha:actual,reference_alpha:alpha});}}
 native[i]=actual?Math.min(255,Math.round(raw[i+2]*255/actual)):24;native[i+1]=actual?Math.min(255,Math.round(raw[i+1]*255/actual)):37;native[i+2]=actual?Math.min(255,Math.round(raw[i]*255/actual)):45;native[i+3]=actual;
 ref[i]=24;ref[i+1]=37;ref[i+2]=45;ref[i+3]=alpha;
 diff[i]=delta;diff[i+1]=a!==b?255:0;diff[i+2]=0;diff[i+3]=255;
}
// Compare linearly interpolated zero crossings on each pixel-grid edge. Screen
// clipping edges are excluded; they are shared viewport boundaries, not contours.
function contour(values,level){const segments=[];for(let y=0;y<h-1;y++)for(let x=0;x<w-1;x++){const p=y*w+x,v=[values[p]-level,values[p+1]-level,values[p+w+1]-level,values[p+w]-level],xy=[[x+.5,y+.5],[x+1.5,y+.5],[x+1.5,y+1.5],[x+.5,y+1.5]],hits=[];for(let e=0;e<4;e++){const b=(e+1)%4;if((v[e]<0)!==(v[b]<0)){const t=v[e]/(v[e]-v[b]);hits.push([xy[e][0]+t*(xy[b][0]-xy[e][0]),xy[e][1]+t*(xy[b][1]-xy[e][1])]);}}if(hits.length===2)segments.push(hits);else if(hits.length===4){const alternate=(v.reduce((a,b)=>a+b,0)<0)!==(v[0]<0);segments.push(alternate?[hits[0],hits[3]]:[hits[0],hits[1]],alternate?[hits[1],hits[2]]:[hits[2],hits[3]]);}}return segments;}
const na=new Uint8Array(w*h);for(let i=0;i<na.length;i++)na[i]=raw[i*4+3];const nc=contour(na,127.5),rc=contour(field,0);
let worstContour={distance:0}; function distances(from,to){const bins=new Map();for(const s of to){for(let y=Math.floor(Math.min(s[0][1],s[1][1]));y<=Math.floor(Math.max(s[0][1],s[1][1]));y++)for(let x=Math.floor(Math.min(s[0][0],s[1][0]));x<=Math.floor(Math.max(s[0][0],s[1][0]));x++){const key=x+','+y;if(!bins.has(key))bins.set(key,[]);bins.get(key).push(s);}}return from.flatMap(s=>[s[0],[(s[0][0]+s[1][0])/2,(s[0][1]+s[1][1])/2],s[1]]).map(p=>{let best=Infinity;for(let dy=-3;dy<=3;dy++)for(let dx=-3;dx<=3;dx++)for(const [a,b]of bins.get((Math.floor(p[0])+dx)+','+(Math.floor(p[1])+dy))||[]){const vx=b[0]-a[0],vy=b[1]-a[1],t=Math.max(0,Math.min(1,((p[0]-a[0])*vx+(p[1]-a[1])*vy)/(vx*vx+vy*vy||1)));best=Math.min(best,Math.hypot(p[0]-a[0]-t*vx,p[1]-a[1]-t*vy));}if(best>worstContour.distance)worstContour={distance:best,point:p};return best;});}
const ds=distances(nc,rc).concat(distances(rc,nc)).sort((a,b)=>a-b);
const contourMax=ds.length?ds[ds.length-1]:0,contourP99=ds.length?ds[Math.min(ds.length-1,Math.floor(ds.length*.99))]:0;
const metrics={fixture:args.case,dpi:scale*96,width:w,height:h,source_sha256:sha256,reference:'8x8 physical-pixel supersampling of original-script window math plus explicitly tagged full-cover/opaque exclusion policy; opaque tint; no labels',native:'production D2D raw premultiplied BGRA readback',contour_comparison:'bidirectional endpoint/midpoint distance to interpolated pixel-grid contour segments; viewport clipping excluded',iou:union?intersection/union:1,disputed_pixels:disputed,disputed_farther_than_one_pixel:farDisputed,far_disputes:farDisputes,alpha_mae:absolute/(w*h),boundary_alpha_mae:bandCount?bandAbsolute/bandCount:0,contour_max_px:Number.isFinite(contourMax)?contourMax:'Infinity: missing contour within 3px search',contour_p99_px:contourP99,thresholds:{iou:.995,alpha_mae:2,boundary_alpha_mae:16,contour_max_px:.5,contour_p99_px:.25,far_disputed:0}};
metrics.worst_contour=worstContour;metrics.pass=metrics.iou>=.995&&metrics.alpha_mae<=2&&metrics.boundary_alpha_mae<=16&&contourMax<=.5&&contourP99<=.25&&farDisputed===0;
// Geometric zero contours must be compared as geometry, not as the 50%-coverage
// isocontour of antialiased pixels (a pixel averages a curved boundary).
const geometryPath=args.contours||args.raw.replace(/\.bgra$/,'.contours.json');
if(!fs.existsSync(geometryPath))throw Error('Missing production contour export: '+geometryPath);
const geometry=JSON.parse(fs.readFileSync(geometryPath));
if(geometry.width!==w||geometry.height!==h||geometry.dpi!==scale*96)throw Error('Contour/readback identity mismatch');
function viewport(s){return [0,w].some(v=>Math.abs(s[0][0]-v)<1e-4&&Math.abs(s[1][0]-v)<1e-4)||[0,h].some(v=>Math.abs(s[0][1]-v)<1e-4&&Math.abs(s[1][1]-v)<1e-4);}
function tileClip(s){return geometry.strips.some(([x,y,bw,bh])=>[x,x+bw].some(v=>Math.abs(s[0][0]-v)<1e-4&&Math.abs(s[1][0]-v)<1e-4)||[y,y+bh].some(v=>Math.abs(s[0][1]-v)<1e-4&&Math.abs(s[1][1]-v)<1e-4));}
const nativeGeometry=geometry.polygons.flatMap(p=>p.map((v,i)=>[v,p[(i+1)%p.length]])).filter(s=>!viewport(s)&&!tileClip(s)&&Math.hypot(s[0][0]-s[1][0],s[0][1]-s[1][1])>1e-8);
const q=.25,nx=Math.round(w/q),ny=Math.round(h/q),referenceGeometry=[];
function oracle(x,y){const px=x/scale,py=y/scale;return Math.min(px,py,960-px,540-py)>emptyInteriorBand?1000000:api.fld(px,py,F)*scale;}
let previous=Float64Array.from({length:nx+1},(_,i)=>oracle(i*q,0));
for(let gy=0;gy<ny;gy++){
 const next=Float64Array.from({length:nx+1},(_,i)=>oracle(i*q,(gy+1)*q));
 for(let gx=0;gx<nx;gx++){
  const v=[previous[gx],previous[gx+1],next[gx+1],next[gx]],mask=v.reduce((m,z,i)=>m|((z<0?1:0)<<i),0);
  if(mask===0||mask===15)continue;
  const xy=[[gx*q,gy*q],[(gx+1)*q,gy*q],[(gx+1)*q,(gy+1)*q],[gx*q,(gy+1)*q]],hits=[];
  for(let e=0;e<4;e++){const b=(e+1)%4;if((v[e]<0)===(v[b]<0))continue;let a=xy[e],c=xy[b],sign=v[e]<0;for(let j=0;j<18;j++){const m=[(a[0]+c[0])/2,(a[1]+c[1])/2];if((oracle(m[0],m[1])<0)===sign)a=m;else c=m;}hits.push([(a[0]+c[0])/2,(a[1]+c[1])/2]);}
  if(hits.length===2)referenceGeometry.push(hits);
  else if(hits.length===4){const alt=(oracle((gx+.5)*q,(gy+.5)*q)<0)!==(v[0]<0);referenceGeometry.push(alt?[hits[0],hits[3]]:[hits[0],hits[1]],alt?[hits[1],hits[2]]:[hits[2],hits[3]]);}
 }previous=next;
}
const referenceZero=referenceGeometry.filter(s=>!viewport(s));
const sampledCoverageWorst=worstContour;worstContour={distance:0};
const geometricDistances=distances(nativeGeometry,referenceZero).concat(distances(referenceZero,nativeGeometry)).sort((a,b)=>a-b);
const geometricMax=geometricDistances.length?geometricDistances[geometricDistances.length-1]:0;
const geometricP99=geometricDistances.length?geometricDistances[Math.ceil(geometricDistances.length*.99)-1]:0;
metrics.alpha50_vs_pixel_sampled_field={max_px:Number.isFinite(contourMax)?contourMax:'Infinity',p99_px:contourP99,worst:sampledCoverageWorst,note:'Diagnostic coverage statistic, not a geometric-zero contour distance'};
metrics.contour_comparison='Actual production polygon segments vs original-script zero contours on independent0.25physicalpixel grid with field bisection; viewport/tile clips excluded. Thresholds unchanged.';
metrics.contour_max_px=Number.isFinite(geometricMax)?geometricMax:'Infinity';
metrics.contour_p99_px=geometricP99;
metrics.worst_contour=worstContour;
metrics.native_geometry_segments=nativeGeometry.length;metrics.reference_geometry_segments=referenceZero.length;
metrics.pass=metrics.iou>=.995&&metrics.alpha_mae<=2&&metrics.boundary_alpha_mae<=16&&geometricMax<=.5&&geometricP99<=.25&&farDisputed===0;
function topology(alpha){const visited=new Uint8Array(w*h),queue=new Int32Array(w*h);let components=0,holes=0;for(let p=0;p<visited.length;p++){if(visited[p])continue;const inside=alpha[p]>=128;let head=0,tail=1,touches=false;queue[0]=p;visited[p]=1;while(head<tail){const q=queue[head++],x=q%w,y=Math.floor(q/w);if(!x||!y||x===w-1||y===h-1)touches=true;for(const [dx,dy]of [[1,0],[-1,0],[0,1],[0,-1],...(inside?[[1,1],[-1,-1],[1,-1],[-1,1]]:[])]){const nx=x+dx,ny=y+dy;if(nx<0||ny<0||nx>=w||ny>=h)continue;const n=ny*w+nx;if(!visited[n]&&(alpha[n]>=128)===inside){visited[n]=1;queue[tail++]=n;}}}if(inside)components++;else if(!touches)holes++;}return {foreground_components_8connected:components,interior_holes_4connected:holes};}
const refAlpha=new Uint8Array(w*h);for(let p=0;p<refAlpha.length;p++)refAlpha[p]=ref[p*4+3];metrics.native_topology=topology(na);metrics.reference_topology=topology(refAlpha);metrics.topology_pass=JSON.stringify(metrics.native_topology)===JSON.stringify(metrics.reference_topology);metrics.pass&&=metrics.topology_pass;
fs.mkdirSync(args.out,{recursive:true});writePng(path.join(args.out,'native.png'),w,h,native);writePng(path.join(args.out,'reference-8x8.png'),w,h,ref);writePng(path.join(args.out,'difference.png'),w,h,diff);
const preview=new Uint8Array(native.length);for(let y=0;y<h;y++)for(let x=0;x<w;x++){const i=(y*w+x)*4,bg=(Math.floor(x/16)+Math.floor(y/16))%2?224:248,a=native[i+3]/255;for(let c=0;c<3;c++)preview[i+c]=Math.round(native[i+c]*a+bg*(1-a));preview[i+3]=255;}writePng(path.join(args.out,'native-checker-preview.png'),w,h,preview);
const crops=[];
function crop(name,cx,cy){
 const size=Math.round(72*scale),x0=Math.max(0,Math.min(w-size,Math.round(cx*scale)-size/2)),y0=Math.max(0,Math.min(h-size,Math.round(cy*scale)-size/2)),cw=Math.min(size,w),ch=Math.min(size,h);
 let total=0,band=0,n=0,inter=0,uni=0,mismatch=0,far=0;
 for(const [label,pixels]of [['native',native],['reference',ref],['difference',diff],['checker-preview',preview]]){
  const cut=new Uint8Array(cw*ch*4);for(let y=0;y<ch;y++)for(let x=0;x<cw;x++){const source=((y+y0)*w+x+x0)*4,target=(y*cw+x)*4;cut.set(pixels.subarray(source,source+4),target);}
  writePng(path.join(args.out,`${name}-${label}.png`),cw,ch,cut);
  if(label==='checker-preview'){const enlarged=new Uint8Array(cw*ch*64*4);for(let y=0;y<ch*8;y++)for(let x=0;x<cw*8;x++){const source=(Math.floor(y/8)*cw+Math.floor(x/8))*4;enlarged.set(cut.subarray(source,source+4),(y*cw*8+x)*4);}writePng(path.join(args.out,`${name}-native-8x.png`),cw*8,ch*8,enlarged);}
 }
 for(let y=y0;y<y0+ch;y++)for(let x=x0;x<x0+cw;x++){const p=y*w+x,d=Math.abs(raw[p*4+3]-ref[p*4+3]),a=raw[p*4+3]>=128,b=ref[p*4+3]>=128;total+=d;if(Math.abs(field[p])<=1){band+=d;n++;}if(a||b)uni++;if(a&&b)inter++;if(a!==b){mismatch++;if(Math.abs(field[p])>1)far++;}}
 const inCrop=s=>s.some(p=>p[0]>=x0&&p[0]<x0+cw&&p[1]>=y0&&p[1]<y0+ch),cd=distances(nativeGeometry.filter(inCrop),referenceZero).concat(distances(referenceZero.filter(inCrop),nativeGeometry)).sort((a,b)=>a-b),max=cd.length?cd[cd.length-1]:0,p99=cd.length?cd[Math.min(cd.length-1,Math.ceil(cd.length*.99)-1)]:0;
 crops.push({name,x:x0,y:y0,width:cw,height:ch,alpha_mae:total/(cw*ch),boundary_alpha_mae:n?band/n:0,iou:uni?inter/uni:1,disputed_pixels:mismatch,disputed_farther_than_one_pixel:far,contour_max_px:Number.isFinite(max)?max:'Infinity',contour_p99_px:p99});
}
for(const [name,x,y]of [['top-left',26,26],['top-right',934,26],['bottom-right',934,514],['bottom-left',26,514]])crop(name,x,y);
function perimeter(p){p=((p%3000)+3000)%3000;return p<960?[p,0]:p<1500?[960,p-960]:p<2460?[2460-p,540]:[0,3000-p];}
fixture.config.gaps.forEach((g,i)=>{if(g.width_pct>0&&g.width_pct<100)for(const [name,sgn]of [['start',-1],['end',1]]){const [x,y]=perimeter((g.center_pct+sgn*g.width_pct/2)*30);crop(`gap-${i}-${name}`,x,y);}});
fixture.config.windows.forEach((b,i)=>{for(const [name,x,y]of [['top-left',b.x0,b.y0],['top-right',b.x1,b.y0],['bottom-right',b.x1,b.y1],['bottom-left',b.x0,b.y1]])if(x>=-36&&x<=996&&y>=-36&&y<=576)crop(`window-${i}-${name}`,x,y);});
metrics.full_cover_suppressed=fixture.full_cover_suppressed;metrics.opaque_exclusion_policy=fixture.opaque_exclusion_policy;
metrics.crops=crops;metrics.crop_alpha_thresholds_pass=crops.every(c=>c.alpha_mae<=2&&c.boundary_alpha_mae<=16&&c.iou>=.995&&c.contour_max_px<=.5&&c.contour_p99_px<=.25&&c.disputed_farther_than_one_pixel===0);metrics.pass&&=metrics.crop_alpha_thresholds_pass;
fs.writeFileSync(path.join(args.out,'metrics.json'),JSON.stringify(metrics,null,2));console.log(JSON.stringify(metrics));process.exitCode=metrics.pass?0:1;
