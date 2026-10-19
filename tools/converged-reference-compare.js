// Reuses the established comparator and ALL its thresholds/crops unchanged.
// Only its reference alpha input and explanatory labels are substituted.
'use strict';
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),Module=require('node:module');
function compileSource(sourcePath,alphaFile,receipt){let code=fs.readFileSync(sourcePath,'utf8');
function once(old,replacement){if(code.split(old).length!==2)throw Error('Comparator substitution no longer unique: '+old);code=code.replace(old,replacement);}
once('const raw=fs.readFileSync(args.raw);',`const raw=fs.readFileSync(args.raw);const convergedAlpha=fs.readFileSync(${JSON.stringify(alphaFile)});if(convergedAlpha.length!==w*h)throw Error('Converged alpha size mismatch');`);
once('if(Math.abs(v)<=2){let inside=0;', 'if(false && Math.abs(v)<=2){let inside=0;');
once('const alpha=Math.round(coverage*255),actual=', 'const alpha=convergedAlpha[p],actual=');
once("'reference-8x8.png'","'reference-converged.png'");
once("fs.writeFileSync(path.join(args.out,'metrics.json')",`metrics.reference='Certified converged original real-expression area; protocols revision1+2; same limits and crop definitions';metrics.convergence_receipt=${JSON.stringify(receipt)};fs.writeFileSync(path.join(args.out,'metrics.json')`);
return code;}
function main(){const args=Object.fromEntries(process.argv.slice(2).reduce((a,v,i,all)=>i%2?a:(a.push([v.replace(/^--/,''),all[i+1]]),a),[]));
if(!['b1','b2'].includes(args.phase)||!args['reference-alpha'])throw Error('Expected --phase b1|b2 --reference-alpha FILE');
const alphaFile=path.resolve(args['reference-alpha']),receipt=JSON.parse(fs.readFileSync(alphaFile+'.json')),sha=b=>crypto.createHash('sha256').update(b).digest('hex');
if(!receipt.complete||receipt.unresolved!==0||receipt.alpha_sha256!==sha(fs.readFileSync(alphaFile))||receipt.native_sha256!==sha(fs.readFileSync(args.raw)))throw Error('Incomplete/mismatched reference receipt');
const {manifest}=require('./converged-reference-harness'),m=manifest();if(receipt.protocol_sha256!==m.protocol_sha256||receipt.protocol_revision2_sha256!==m.protocol_revision2_sha256)throw Error('Reference protocol identity mismatch');
if(receipt.id!==`${args.phase}/${args.case}/${Number(args.dpi||96)}`||receipt.reference_sources_sha256!==sha(Buffer.from(JSON.stringify(m.sources)))||receipt.contours_sha256!==sha(fs.readFileSync(args.raw.replace(/\.bgra$/,'.contours.json'))))throw Error('Reference case/source/contour identity mismatch');
const sourcePath=path.join(__dirname,args.phase==='b1'?'compare-visual.js':'b2-compare-tiled.js'),code=compileSource(sourcePath,alphaFile,receipt);
const child=new Module(sourcePath,module);child.filename=sourcePath;child.paths=module.paths;child._compile(code,sourcePath);
}
module.exports={compileSource};if(require.main===module)main();
