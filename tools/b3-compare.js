// Bounded B3 fixture reuse of the established B2 comparator; no new distance math.
const fs=require('node:fs'),path=require('node:path'),Module=require('node:module'),crypto=require('node:crypto');
const filename=path.join(__dirname,'b2-compare-tiled.js');
let source=fs.readFileSync(filename,'utf8');
function replace(before,after){if(source.split(before).length!==2)throw Error('Comparator anchor changed: '+before);source=source.replace(before,after);}
replace("require('./b2-reference')","require('./b3-reference-adapter')");
const b3=JSON.parse(fs.readFileSync(path.join(__dirname,'../docs/evidence/b3/geometry/goldens.json')));
const cases=b3.cases.map(c=>({name:c.name,config:{thickness:26,inner_corner_radius:28,end_fillet:20,gaps:[],sections:c.sections,window:c.window,windows:[c.window]}}));
replace("const goldens=JSON.parse(fs.readFileSync(path.join(__dirname,'../docs/evidence/b2/geometry/goldens.json')));",'const goldens='+JSON.stringify({source_sha256:b3.source_sha256,cases})+';');
// B2's border-only empty-interior shortcut is invalid for B3 section coverage.
// Disable it rather than change sampling, field math, numeric gates or geometry checks.
replace('const emptyInteriorBand=fixture.config.thickness+F.B.length*fixture.config.inner_corner_radius/4+F.k/4+3/scale;','const emptyInteriorBand=Infinity;');
replace('8x8 physical-pixel supersampling of original-script window math plus explicitly tagged full-cover/opaque exclusion policy; opaque tint; no labels','8x8 original-script section frame/fld; same coverage and thresholds; labels disabled; B2 empty-interior shortcut disabled');
const anchor='metrics.full_cover_suppressed=fixture.full_cover_suppressed;';
replace(anchor,`fixture.config.sections.forEach((s,i)=>{
 const d=s.current_depth??s.depth;
 const points=s.edge==='top'?[[s.from,0],[s.to,0],[s.from,d],[s.to,d]]:
 s.edge==='bottom'?[[s.from,540],[s.to,540],[s.from,540-d],[s.to,540-d]]:
 s.edge==='right'?[[960,s.from],[960,s.to],[960-d,s.from],[960-d,s.to]]:
 [[0,s.from],[0,s.to],[d,s.from],[d,s.to]];
 points.forEach(([x,y],j)=>crop('section-'+i+'-corner-'+j,x,y));
});\n`+anchor);
console.error('B3 reuses comparator SHA256 '+crypto.createHash('sha256').update(fs.readFileSync(filename)).digest('hex')+'; all numeric thresholds unchanged; section fixture/crops and shortcut disabling only.');
const runner=new Module(filename,module);runner.filename=filename;runner.paths=module.paths;runner._compile(source,filename);
