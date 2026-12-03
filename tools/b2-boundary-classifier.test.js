const assert=require('node:assert/strict'),fs=require('node:fs');
const {boundaryClassifier}=require('./b2-boundary-classifier');
const rect=(x0,y0,x1,y1)=>[[x0,y0],[x1,y0],[x1,y1],[x0,y1]];
const results=[];function check(name,geometry,segment,expected){const c=boundaryClassifier(geometry);assert.equal(c.artificial(segment),expected,name);results.push({name,artificial:expected,stats:c.stats});}
check('adjacent tile closures at128 are artificial',{polygons:[rect(0,0,128,32),rect(128,0,256,32)],tiles:[[0,0,128,64],[128,0,128,64]]},[[128,4],[128,28]],true);
check('actual straight outer contour at128 is retained',{polygons:[rect(0,0,128,32)],tiles:[[0,0,128,64],[128,0,128,64]]},[[128,4],[128,28]],false);
check('alternate-fill hole boundary at128 is retained',{polygons:[rect(0,0,256,64),rect(128,8,200,56)],tiles:[[0,0,128,64],[128,0,128,64]]},[[128,12],[128,52]],false);
check('horizontal artificial strip closure is removed',{polygons:[rect(0,0,32,128),rect(0,128,32,256)],tiles:[[0,0,64,128],[0,128,64,128]]},[[4,128],[28,128]],true);
check('horizontal actual contour at128 is retained',{polygons:[rect(0,0,32,128)],tiles:[[0,0,64,128],[0,128,64,128]]},[[4,128],[28,128]],false);
check('unrelated tile coordinate outside its span does not exclude contour',{polygons:[rect(0,100,128,140)],tiles:[[0,0,128,64]]},[[128,104],[128,136]],false);
const parity=boundaryClassifier({polygons:[rect(0,0,256,64),rect(128,8,200,56)],tiles:[[0,0,256,64]]});assert.equal(parity.occupied(100,20),true);assert.equal(parity.occupied(150,20),false);assert.equal(parity.occupied(300,20),false);
const evidence={pass:true,tests:results,alternate_fill_hole_and_outside_checks:true};
if(process.argv[2])fs.writeFileSync(process.argv[2],JSON.stringify(evidence,null,2));console.log(JSON.stringify(evidence));
