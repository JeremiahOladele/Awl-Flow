"""Present every saved 2x failure. No rendering, new reference math, or metric edits."""
import hashlib
import json
from pathlib import Path
from PIL import Image, ImageChops, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / 'docs/evidence/b2/visual/raster2x-final'
OUT = ROOT / 'docs/evidence/b2/visual/owner-review'
OUT.mkdir(exist_ok=True)
FONT = ImageFont.truetype('C:/Windows/Fonts/consola.ttf', 16)
SMALL = ImageFont.truetype('C:/Windows/Fonts/consola.ttf', 13)


def failed(metric):
    tests = [('iou', lambda v: v < .995), ('alpha_mae', lambda v: v > 2),
             ('boundary_alpha_mae', lambda v: v > 16), ('contour_max_px', lambda v: v > .5),
             ('contour_p99_px', lambda v: v > .25), ('disputed_farther_than_one_pixel', lambda v: v > 0)]
    return {k: metric[k] for k, predicate in tests if k in metric and predicate(metric[k])}


def shown(image):
    # Identical backgrounds for both original RGBA images; no alpha amplification.
    bg = Image.new('RGBA', image.size, (235, 235, 235, 255))
    return Image.alpha_composite(bg, image.convert('RGBA')).convert('RGB')


rows = []
for folder in sorted(SOURCE.iterdir()):
    metric_file = folder / 'metrics.json'
    if not metric_file.exists():
        continue
    m = json.loads(metric_file.read_text(encoding='utf8'))
    if m['pass']:
        continue
    ref = Image.open(folder / 'reference-8x8.png').convert('RGBA')
    native = Image.open(folder / 'native.png').convert('RGBA')
    crops = [c for c in m['crops'] if failed(c)]
    globals_failed = failed(m)
    if not m['topology_pass']:
        globals_failed['topology'] = [m['reference_topology'], m['native_topology']]
    # Global/topology failures also get samples along the disputed visible rim.
    if globals_failed:
        ra, na = ref.getchannel('A'), native.getchannel('A')
        disputed = [(x, y) for y in range(ref.height) for x in range(ref.width)
                    if (ra.getpixel((x, y)) >= 128) != (na.getpixel((x, y)) >= 128)]
        for index in sorted(set([0, len(disputed)//2, len(disputed)-1])) if disputed else []:
            x, y = disputed[index]
            x0, y0 = max(0, min(ref.width-72, x-36)), max(0, min(ref.height-36, y-18))
            box = {'name': f'global-dispute-{x}-{y}', 'x': x0, 'y': y0, 'width': 72, 'height': 36}
            if not any(c['x'] == x0 and c['y'] == y0 for c in crops):
                crops.append(box)
    assert crops, folder.name
    height = 150 + sum(70 + c['height'] * 5 for c in crops)
    column = max(600, max(c['width']*5 for c in crops))
    canvas = Image.new('RGB', (column*2+38, height), 'white')
    draw = ImageDraw.Draw(canvas)
    draw.text((12, 10), f"{m['fixture']} @ {m['dpi']} DPI — ORIGINAL RESULT: FAIL", fill='black', font=FONT)
    draw.text((12, 37), 'LEFT: original 8x8 reference    RIGHT: validated 2x production    5x nearest-neighbor zoom', fill='black', font=SMALL)
    draw.text((12, 61), f"Global IoU {m['iou']:.9f}; alpha MAE {m['alpha_mae']:.6f}; contour max {m['contour_max_px']:.6f}px; p99 {m['contour_p99_px']:.6f}px", fill='black', font=SMALL)
    draw.text((12, 84), f"Topology pass={m['topology_pass']}; far disputes={m['disputed_farther_than_one_pixel']}; thresholds unchanged", fill='black', font=SMALL)
    draw.text((12, 107), 'FAIL: ' + (str(globals_failed)[:155] if globals_failed else 'crop metrics below'), fill=(160,0,0), font=SMALL)
    y = 150
    for c in crops:
        rect = (c['x'], c['y'], c['x']+c['width'], c['y']+c['height'])
        draw.text((12,y), f"{c['name']} — source {rect}; failed {failed(c)}", fill=(140,0,0), font=SMALL)
        y += 28
        for image, x in [(ref, 12), (native, column+26)]:
            pic = shown(image.crop(rect)).resize((c['width']*5,c['height']*5),Image.Resampling.NEAREST)
            canvas.paste(pic, (x,y))
        y += c['height']*5 + 42
    file = OUT / f'{folder.name}.png'
    canvas.save(file)
    rows.append({'case': folder.name, 'image': file.name, 'metrics': str(metric_file.relative_to(ROOT)).replace('\\','/'),
                 'global_failures': globals_failed, 'crops': crops,
                 'reference_sha256': hashlib.sha256((folder/'reference-8x8.png').read_bytes()).hexdigest(),
                 'production_sha256': hashlib.sha256((folder/'native.png').read_bytes()).hexdigest(),
                 'review_image_sha256': hashlib.sha256(file.read_bytes()).hexdigest()})
assert len(rows) == 15, len(rows)
(OUT/'manifest.json').write_text(json.dumps(rows,indent=2)+'\n',encoding='utf8')
lines = ['# All 15 original 2x visual failures', '', 'Every result remains FAIL against its unchanged numeric gate. '
         'Images use the saved original 8x8 reference and validated 2x production bytes on the same background. '
         'No new oracle, alpha amplification, reference substitution or threshold change. All failing crops are included; '
         'global/topology failures also show rim samples. Full metrics and source images remain in raster2x-final.', '']
for row in rows:
    lines += [f"## {row['case']}", '', f"![{row['case']}]({row['image']})", '',
              f"[Unchanged metrics](../raster2x-final/{row['case']}/metrics.json)", '']
(OUT/'README.md').write_text('\n'.join(lines).rstrip()+'\n',encoding='utf8')
print(f'Prepared {len(rows)} failure comparisons; no source evidence or metrics modified.')
