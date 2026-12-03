"""Auditable guard comparison at every old/new failing crop; no metric edits."""
from pathlib import Path
import json, hashlib
from PIL import Image, ImageDraw, ImageFont

ROOT=Path(__file__).resolve().parents[1]
BASE=ROOT/'docs/evidence/b2/visual'
OUT=BASE/'guard-owner-review';OUT.mkdir(exist_ok=True)
font=ImageFont.truetype('C:/Windows/Fonts/consola.ttf',15)
small=ImageFont.truetype('C:/Windows/Fonts/consola.ttf',13)

def failures(m):
    predicates={'iou':lambda x:x<.995,'alpha_mae':lambda x:x>2,'boundary_alpha_mae':lambda x:x>16,
                'contour_max_px':lambda x:isinstance(x,str) or x>.5,'contour_p99_px':lambda x:isinstance(x,str) or x>.25,
                'disputed_farther_than_one_pixel':lambda x:x>0}
    return {k:m[k] for k,p in predicates.items() if k in m and p(m[k])}

def on_gray(image):
    return Image.alpha_composite(Image.new('RGBA',image.size,(235,235,235,255)),image.convert('RGBA')).convert('RGB')

manifest=[]
for old in json.loads((BASE/'owner-review/manifest.json').read_text(encoding='utf8')):
    name=old['case'];folder=BASE/'reference-plus-guard'/name
    m=json.loads((folder/'metrics.json').read_text(encoding='utf8'))
    om=json.loads((BASE/'raster2x-final'/name/'metrics.json').read_text(encoding='utf8'))
    wanted={c['name'] for c in om['crops'] if failures(c)}|{c['name'] for c in m['crops'] if failures(c)}
    crops=[c for c in m['crops'] if c['name'] in wanted]
    ref=Image.open(folder/'reference-8x8.png').convert('RGBA')
    native=Image.open(folder/'native.png').convert('RGBA')
    previous=Image.open(BASE/'raster2x-final'/name/'native.png').convert('RGBA')
    # Always show a policy-change detail if a pixel was actually removed.
    pa,na=previous.getchannel('A'),native.getchannel('A')
    changed=[(x,y)for y in range(native.height)for x in range(native.width)if pa.getpixel((x,y))>0 and na.getpixel((x,y))==0]
    detail=None
    if changed:
        x,y=changed[len(changed)//2]
        detail={'name':'Policy change: previous production LEFT, guard production RIGHT','x':max(0,min(native.width-96,x-48)),
                'y':max(0,min(native.height-48,y-24)),'width':96,'height':48}
    rows=([detail]if detail else[])+crops
    column=max(600,max(c['width']*5 for c in rows));height=145+sum(65+c['height']*5 for c in rows)
    canvas=Image.new('RGB',(column*2+38,height),'white');d=ImageDraw.Draw(canvas)
    d.text((12,10),f"{name}: original FAIL retained; reference PLUS guard = {'PASS'if m['pass']else'FAIL'}",font=font,fill='black')
    d.text((12,37),'Guard rows: LEFT separately labeled 8x8 reference+guard; RIGHT production2x. 5x zoom.',font=small,fill='black')
    d.text((12,62),f"IoU={m['iou']:.9f}; alphaMAE={m['alpha_mae']:.6f}; max={m['contour_max_px']:.6f}px; p99={m['contour_p99_px']:.6f}px",font=small,fill='black')
    d.text((12,87),f"Topology pass={m['topology_pass']}; global failed metrics={failures(m)}",font=small,fill=(140,0,0))
    d.text((12,112),'No thresholds changed. Every old/new failing crop retained. Policy-change row is explicitly labeled.',font=small,fill='black')
    y=145
    for c in rows:
        rect=(c['x'],c['y'],c['x']+c['width'],c['y']+c['height'])
        d.text((12,y),c['name']+(''if c is detail else f"; failed now {failures(c)}; region {rect}"),font=small,fill=(140,0,0))
        y+=27
        left=previous if c is detail else ref
        for image,x in[(left,12),(native,column+26)]:
            canvas.paste(on_gray(image.crop(rect)).resize((c['width']*5,c['height']*5),Image.Resampling.NEAREST),(x,y))
        y+=c['height']*5+38
    file=OUT/(name+'.png');canvas.save(file)
    manifest.append({'case':name,'original_pass':False,'guard_pass':m['pass'],'global_failures':failures(m),'topology_pass':m['topology_pass'],
                     'crops':crops,'policy_detail':detail,'image':file.name,'sha256':hashlib.sha256(file.read_bytes()).hexdigest()})
(OUT/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n',encoding='utf8')
lines=['# Separate reference-plus-guard review','',
       'All15 original failed results remain unchanged in raster2x-final and owner-review. '
       'These images use the explicitly approved geometry deviation with the original8x8 coverage and unchanged product limits. '
       'No convergence certification or renderer replacement. See labels for old-production/new-production policy detail rows.','',
       '| Case | Original | Reference plus guard | Remaining failed gates |','|---|---|---|---|']
for row in manifest:
    remaining=[f"global {row['global_failures']}"]if row['global_failures']else[]
    if not row['topology_pass']:remaining+=['topology']
    remaining += [c['name']+': '+str(failures(c))for c in row['crops']if failures(c)]
    lines.append(f"| [{row['case']}]({row['image']}) | FAIL | {'PASS'if row['guard_pass']else'FAIL'} | {'; '.join(remaining)or'None'} |")
for row in manifest:
    lines+=['',f"## {row['case']}",'',f"![{row['case']}]({row['image']})",'',
            f"[Original failure](../owner-review/{row['case']}.png) · [Unchanged guard metrics](../reference-plus-guard/{row['case']}/metrics.json)"]
(OUT/'README.md').write_text('\n'.join(lines)+'\n',encoding='utf8')
print(f'Created separate guard comparisons for all{len(manifest)} original failures.')
