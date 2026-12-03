// TEST-ONLY owner-approved straight-edge guard adapter.
// Keeps the pinned original sd/smin/smax and 8x8 coverage; this is a labeled
// product-policy extension, never a replacement for original B2 evidence.
const original = require('./b2-reference');
const POLICY = 'B2 owner-approved C1 straight-edge screen-fillet guard';
function reference(options) {
  const result = original.reference(options), api = result.api;
  const configureOriginal = api.configure.bind(api);
  let spans = [[], [], [], []];
  api.configure = function(config) {
    configureOriginal(config);
    spans = [[], [], [], []];
    const cap = Math.max(0, Math.min(config.end_fillet, config.thickness - 1));
    if (!cap) return;
    // Derive spans from original raw rectangles, independently of Rust's
    // margin-expanded window storage. Corners remain protected.
    for (const w of config.windows) {
      const radius = Math.min(config.window_spec.corner_radius,
        (w.x1-w.x0)/2, (w.y1-w.y0)/2);
      const projections = [
        [w.y0<=0 && w.y1>=0, w.x0, w.x1],
        [w.x0<=960 && w.x1>=960, w.y0, w.y1],
        [w.y0<=540 && w.y1>=540, w.x0, w.x1],
        [w.x0<=0 && w.x1>=0, w.y0, w.y1],
      ];
      projections.forEach(([covers,a,b], edge) => {
        const start=a+radius, end=b-radius;
        if (covers && end>start) spans[edge].push({start,end,taper:Math.min(cap,(end-start)/2)});
      });
    }
  };
  const ease=t => { t=Math.max(0,Math.min(1,t)); return t*t*(3-2*t); };
  api.guard_weights = function(x,y) {
    return spans.map((list,edge) => {
      const u=edge%2===0 ? x : y;
      let weight=0;
      for (const s of list) if (u>s.start && u<s.end) {
        weight=Math.max(weight,ease((u-s.start)/s.taper)*ease((s.end-u)/s.taper));
      }
      return weight;
    });
  };
  api.generalized = function(x,y,F) {
    let db=1e9;
    for (const b of F.B) db=api.smin(db,api.sd(x,y,b,14),cor);
    for (const w of F.windows) db=api.smax(db,-api.sd(x,y,w,spec.corner_radius),spec.smoothing);
    const weights=this.guard_weights(x,y);
    let fil;
    if (weights.every(w=>w===0)) fil=api.smin(db,Math.min(x,y,960-x,540-y),F.k);
    else fil=Math.min(...[y,960-x,540-y,x].map((distance,i)=>api.smin(db,distance,F.k*(1-weights[i]))));
    return Math.min(fil,db);
  };
  // Original frame objects do not expose S.cor/window_spec. Freeze configured
  // scalar values in this adapter, without rewriting original primitives.
  let spec, cor;
  const configureGuard=api.configure.bind(api);
  api.configure=function(config) { spec={...config.window_spec}; cor=config.inner_corner_radius; configureGuard(config); };
  return {...result,policy:POLICY};
}
module.exports={...original,reference,POLICY};
