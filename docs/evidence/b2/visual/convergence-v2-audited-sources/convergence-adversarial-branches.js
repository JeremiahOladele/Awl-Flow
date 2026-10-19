// Independent source-validation lattice only. Does not integrate case coverage,
// read native pixels, compare visual metrics, or run a production matrix.
'use strict';
const fs=require('node:fs'),crypto=require('node:crypto'),assert=require('node:assert/strict');
const {manifest}=require('./converged-reference-harness');
const {buildProof}=require('./converged-reference-proof');
const R=require('./converged-reference-rational');
const factories={b1:require('./reference-renderer').reference,b2:require('./b2-reference').reference};
const m=manifest(),rows=[];let enclosures=0,certificates=0,nonAffine=0,maxScalarError=0;
for(const item of m.cases){
 const {api}=factories[item.phase]();api.configure(item.config);
 const scale=item.dpi/96,F=api.frame(),proof=buildProof({api,config:item.config,scale,kind:item.phase});
 const anchors=[[.125,.375],[13.125,13.375],[25.125,25.375],[300.125,12.375],[479.125,.375],[958.125,538.375]];
 for(const b of F.B.slice(0,2))anchors.push([b[0]+b[2]-13.125,b[1]+b[3]-13.375]);
 if(F.windows?.length){const b=F.windows[0];anchors.push([b[0]-b[2]+17.125,b[1]-b[3]+17.375]);}
 let accepted=0,rejected=0,caseError=0;
 for(const [ax,ay]of anchors){
  const cell={x0:ax*scale,y0:ay*scale,x1:ax*scale+1,y1:ay*scale+1},bounds=proof.bounds(cell),cert=proof.exactArea(cell);
  if(cert){accepted++;certificates++;}else{rejected++;nonAffine++;}
  const coeff=cert?.coefficients.map(q=>R.numeric({n:BigInt(q.n),d:BigInt(q.d)}));
  for(const tx of [0,.25,.5,.75,1])for(const ty of [0,.25,.5,.75,1]){
   const x=cell.x0+tx,y=cell.y0+ty,v=proof.point(x,y);
   assert(v>=bounds.lo&&v<=bounds.hi,`${item.id}: whole-cell enclosure misses scalar at ${x},${y}`);enclosures++;
   if(coeff){const predicted=coeff[0]*x+coeff[1]*y+coeff[2],error=Math.abs(predicted-v);caseError=Math.max(caseError,error);assert(error<=1e-9,`${item.id}: affine certificate mismatch ${error}`);}
  }
 }
 maxScalarError=Math.max(maxScalarError,caseError);rows.push({id:item.id,accepted,rejected,max_scalar_error:caseError});
}
const after=manifest();assert.deepEqual(after,m,'Source/manifest changed while validation ran');
assert.equal(rows.length,136);assert(certificates>0&&nonAffine>0);
const result={scope:'Independent source-validation lattice, no case coverage integration or native comparisons',pass:true,protocol_sha256:m.protocol_sha256,protocol_revision2_sha256:m.protocol_revision2_sha256,sources:m.sources,cases:rows.length,scalar_enclosures:enclosures,affine_certificates:certificates,non_affine_cells:nonAffine,max_affine_scalar_error:maxScalarError,rows};
const output=process.argv[2];if(output)fs.writeFileSync(output,JSON.stringify(result,null,2));
console.log(JSON.stringify({...result,rows:undefined,sources:undefined}));
