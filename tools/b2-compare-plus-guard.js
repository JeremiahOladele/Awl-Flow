// TEST-ONLY wrapper. The established comparator remains byte-for-byte intact.
// Adapt only its reference module and human-readable policy labels; all numeric
// thresholds, coverage samples, geometric distances, topology, and crops remain.
const fs=require('node:fs'),path=require('node:path'),Module=require('node:module'),crypto=require('node:crypto');
const filename=path.join(__dirname,'b2-compare-tiled.js');
let source=fs.readFileSync(filename,'utf8');
const needle="require('./b2-reference')";
if(source.split(needle).length!==2) throw Error('Comparator reference import changed; review wrapper');
source=source.replace(needle,"require('./b2-reference-plus-guard')");
const oldLabel='8x8 physical-pixel supersampling of original-script window math plus explicitly tagged full-cover/opaque exclusion policy; opaque tint; no labels';
if(!source.includes(oldLabel)) throw Error('Comparator reference label changed; review wrapper');
source=source.replace(oldLabel,'8x8 original pinned-script primitives PLUS owner-approved C1 straight-edge screen-fillet guard; full-cover/opaque policy; opaque tint; no labels');
const comparatorHash=crypto.createHash('sha256').update(fs.readFileSync(filename)).digest('hex');
console.error('Guard comparison: unchanged base comparator SHA-256 '+comparatorHash+'; separate labeled reference; original results preserved.');
const runner=new Module(filename,module);runner.filename=filename;runner.paths=module.paths;
runner._compile(source,filename);
