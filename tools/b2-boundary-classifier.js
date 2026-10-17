// Test-only boundary classification of the exact exported D2D alternate-fill path.
// Artificial tile closures have equal aggregate fill on their two sides; genuine
// contours remain even when they happen to coincide with a tile coordinate.
function boundaryClassifier({polygons,tiles,strips}){
 const loops=polygons.filter(p=>p.length>=3).map(points=>{
  const xs=points.map(p=>p[0]),ys=points.map(p=>p[1]),buckets=new Map();
  for(let i=0;i<points.length;i++){const a=points[i],b=points[(i+1)%points.length];if(a[1]===b[1])continue;
   for(let y=Math.floor(Math.min(a[1],b[1])/8);y<=Math.floor(Math.max(a[1],b[1])/8);y++){if(!buckets.has(y))buckets.set(y,[]);buckets.get(y).push([a,b]);}}
  return {x0:Math.min(...xs),y0:Math.min(...ys),x1:Math.max(...xs),y1:Math.max(...ys),buckets};
 });
 function occupied(x,y){let inside=false;for(const p of loops){if(x<p.x0||x>p.x1||y<p.y0||y>p.y1)continue;
  for(const [a,b]of p.buckets.get(Math.floor(y/8))||[])if((a[1]>y)!==(b[1]>y)&&x<(b[0]-a[0])*(y-a[1])/(b[1]-a[1])+a[0])inside=!inside;
 }return inside;}
 function candidate([a,b]){const tolerance=1e-4;return (tiles||strips).some(([x,y,w,h])=>
  ([x,x+w].some(v=>Math.abs(a[0]-v)<tolerance&&Math.abs(b[0]-v)<tolerance)&&Math.min(a[1],b[1])>=y-tolerance&&Math.max(a[1],b[1])<=y+h+tolerance)||
  ([y,y+h].some(v=>Math.abs(a[1]-v)<tolerance&&Math.abs(b[1]-v)<tolerance)&&Math.min(a[0],b[0])>=x-tolerance&&Math.max(a[0],b[0])<=x+w+tolerance));}
 const stats={tile_candidate_segments:0,artificial_seams_removed:0,genuine_tile_aligned_contours_retained:0};
 function artificial(segment){if(!candidate(segment))return false;stats.tile_candidate_segments++;
  const [a,b]=segment,dx=b[0]-a[0],dy=b[1]-a[1],length=Math.hypot(dx,dy);if(length<=1e-8)return true;
  const x=(a[0]+b[0])/2,y=(a[1]+b[1])/2,e=1e-4,nx=-dy/length*e,ny=dx/length*e;
  const seam=occupied(x+nx,y+ny)===occupied(x-nx,y-ny);
  if(seam)stats.artificial_seams_removed++;else stats.genuine_tile_aligned_contours_retained++;return seam;
 }
 return {occupied,artificial,stats};
}
module.exports={boundaryClassifier};
