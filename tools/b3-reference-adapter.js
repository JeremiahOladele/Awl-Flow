// Fixture adapter only: execute the existing pinned original-script frame/fld unchanged.
const original=require('./reference-renderer');
function reference(){
 const result=original.reference(),api=result.api,configure=api.configure.bind(api);
 api.configure=function(c){configure(c);api.configureSections(c.sections,c.window,40);};
 return result;
}
module.exports={reference,writePng:original.writePng};
