'use strict';
const test=require('node:test'),assert=require('node:assert/strict'),fs=require('node:fs'),os=require('node:os'),path=require('node:path'),vm=require('node:vm');
const {supportInventory,alphaPng}=require('./converged-reference-run'),{compileSource}=require('./converged-reference-compare'),{writePng}=require('./reference-renderer');
const {validateConfig}=require('./converged-reference-provenance');

test('benchmark refuses to overwrite preserved results',()=>{
 const cp=require('node:child_process');
 const dir=fs.mkdtempSync(path.join(os.tmpdir(),'awl-convergence-preserve-'));
 const file=path.join(dir,'preserved.json'),marker='{"preserved":true}\n';
 try {
  fs.writeFileSync(file,marker);
  const run=cp.spawnSync(process.execPath,[path.join(__dirname,'converged-reference-benchmark.js'),'--out',file],{encoding:'utf8'});
  assert.notEqual(run.status,0);
  assert.match(run.stderr,/EEXIST/);
  assert.equal(fs.readFileSync(file,'utf8'),marker);
 } finally {fs.unlinkSync(file);fs.rmdirSync(dir);}
});
test('old PNG alpha decoder preserves reference bytes',()=>{const dir=fs.mkdtempSync(path.join(os.tmpdir(),'awl-convergence-test-'));try{const file=path.join(dir,'reference.png'),rgba=Buffer.from([24,37,45,0,24,37,45,127,24,37,45,128,24,37,45,255]);writePng(file,2,2,rgba);assert.deepEqual(alphaPng(file,2,2),Buffer.from([0,127,128,255]));}finally{fs.rmSync(dir,{recursive:true});}});
test('support audit retains sub-byte witnesses, native-absent islands and UNKNOWN',()=>{const s=Uint8Array.from([1,0,0,1,0,0,0,0,2]),native=Buffer.alloc(9*4),r=supportInventory(s,native,3,3);assert.equal(r.unknown_support_pixels,1);assert.deepEqual(r.positive_reference_native_zero_pixels,[0,3]);assert.equal(r.reference_positive_components_8connected[0].wholly_absent_in_native,true);assert.equal(r.support_review_required,true);native[3]=1;const partial=supportInventory(s,native,3,3);assert.equal(partial.reference_positive_components_8connected[0].wholly_absent_in_native,false);assert.deepEqual(partial.positive_reference_native_zero_pixels,[3]);});
test('comparator wrapper substitutes only coverage/labels, keeps every old threshold and crop code',()=>{for(const file of ['compare-visual.js','b2-compare-tiled.js']){const original=fs.readFileSync(path.join(__dirname,file),'utf8'),code=compileSource(path.join(__dirname,file),'C:/safe-test/reference-alpha.bin',{complete:true,unresolved:0});new vm.Script(code);assert(code.includes('const alpha=convergedAlpha[p],actual='));assert(code.includes("'reference-converged.png'"));for(const line of original.split('\n').filter(l=>l.includes('thresholds:')||l.includes('crop_alpha_thresholds_pass=')||l.startsWith('for(const [name,x,y]of ')||l.startsWith('fixture.config.gaps.forEach')||l.startsWith('fixture.config.windows.forEach')))assert(code.includes(line),`modified acceptance/crop line in ${file}`);}});
test('B2 audit oracle includes approved hard cuts; continuous proof oracle intentionally excludes them',()=>{const {reference,fixtures}=require('./b2-reference'),{api}=reference(),config={...fixtures()[0].config,opaque_rects:[{creation_id:1,x0:10,y0:10,x1:20,y1:20}]};api.configure(config);let F=api.frame();assert.equal(api.fld(15,15,F),1e9);assert.notEqual(api.generalized(15,15,F),1e9);for(const p of [[125,32],[300,100],[900,500]])assert.equal(api.fld(...p,F),api.generalized(...p,F));api.configure({...config,windows:[{creation_id:1,x0:0,y0:0,x1:960,y1:540}]});F=api.frame();assert(api.full_cover());assert.equal(api.fld(480,270,F),1e9);});
test('native configuration provenance checks geometry values and gap placement',()=>{const item={phase:'b1',config:{thickness:26,inner_corner_radius:28,end_fillet:20,border_box_corner_radius:14,gaps:[{center_pct:16,width_pct:6}]}},text='border_thickness = 26\ninner_corner_radius = 28\nend_fillet = 20\nborder_box_corner_radius = 14\n[[gap]]\ncenter_pct = 16\nwidth_pct = 6\n';validateConfig(text,item);assert.throws(()=>validateConfig(text.replace('26','27'),item));assert.throws(()=>validateConfig(text.replace('16','17'),item));});
