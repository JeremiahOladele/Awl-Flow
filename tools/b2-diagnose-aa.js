// Evidence-only exact polygon pixel clipping and original-field sampling; no product changes.
const fs=require('node:fs'),path=require('node:path');
const {reference,fixtures}=require('./b2-reference');
const dir=path.resolve(process.argv[2]||'docs/evidence/b2/visual/refined-top-bite-96');
const geometry=JSON.parse(fs.readFileSync(path.join(dir,'native.contours.json')));
const raw=fs.readFileSync(path.join(dir,'native.bgra'));
const {api}=reference();api.configure(fixtures().find(f=>f.name==='top-bite').config);const F=api.frame();
function clip(poly,axis,limit,greater){const out=[];for(let i=0;i<poly.length;i++){const a=poly[i],b=poly[(i+1)%poly.length],av=a[axis]-limit,bv=b[axis]-limit,ai=greater?av>=0:av<=0,bi=greater?bv>=0:bv<=0;if(ai)out.push(a);if(ai!==bi){const t=av/(av-bv);out.push([a[0]+t*(b[0]-a[0]),a[1]+t*(b[1]-a[1])]);}}return out;}
function area(poly){let sum=0;for(let i=0;i<poly.length;i++){const a=poly[i],b=poly[(i+1)%poly.length];sum+=a[0]*b[1]-b[0]*a[1];}return Math.abs(sum/2);}
function pixelArea(x,y,quantize=false){let total=0,contributors=0;for(let poly of geometry.polygons){if(quantize)poly=poly.map(p=>p.map(Math.fround));poly=clip(poly,0,x,true);poly=clip(poly,0,x+1,false);poly=clip(poly,1,y,true);poly=clip(poly,1,y+1,false);const a=area(poly);if(a>1e-10){total+=a;contributors++;}}return {alpha:total*255,contributors};}
function fieldCoverage(x,y,n){let inside=0;for(let sy=0;sy<n;sy++)for(let sx=0;sx<n;sx++)inside+=api.sample(x+(sx+.5)/n,y+(sy+.5)/n,F)<0;return inside/n/n*255;}
const pixels=[[300,0],[288,8],[286,14],[283,22],[282,23],[278,25]];
const result=pixels.map(([x,y])=>({x,y,native:raw[(y*geometry.width+x)*4+3],polygon:pixelArea(x,y),polygon_f32:pixelArea(x,y,true),field_2x2:fieldCoverage(x,y,2),field_4x4:fieldCoverage(x,y,4),field_8x8:fieldCoverage(x,y,8),field_16x16:fieldCoverage(x,y,16),field_64x64:fieldCoverage(x,y,64),field_256x256:fieldCoverage(x,y,256)}));
fs.writeFileSync(path.join(dir,'polygon-aa-diagnostic.json'),JSON.stringify(result,null,2));console.log(JSON.stringify(result,null,2));
