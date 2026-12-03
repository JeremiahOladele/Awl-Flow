"""Account for existing corner hairlines without changing comparisons or gates."""
from pathlib import Path
import hashlib
import json
from PIL import Image

BASE = Path(__file__).resolve().parents[1] / 'docs/evidence/b2/visual'
CASES = ['two-half-monitor-windows-96', 'workarea-plus-taskbar-96',
         'taskbar-bottom-96', 'workarea-normal-bounds-96']
result = {'method': 'Alpha > 0, 8-connected components. Corner hairlines are disconnected components wholly within a 32x32 physical-pixel monitor-corner square. All components are retained, including intended border and non-corner remnants. No alpha threshold, morphology, or comparator changes.', 'cases': []}
for name in CASES:
    row = {'case': name, 'classification': '(b) comparator artifact — owner review', 'images': {}}
    for filename in ['reference-8x8.png', 'native.png']:
        path = BASE / 'reference-plus-guard' / name / filename
        alpha = Image.open(path).getchannel('A')
        w, h = alpha.size
        pixels = alpha.load()
        left = {(x, y) for y in range(h) for x in range(w) if pixels[x, y] > 0}
        components = []
        while left:
            todo, points = [left.pop()], []
            while todo:
                x, y = todo.pop()
                points.append((x, y))
                for dx, dy in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)]:
                    q = x + dx, y + dy
                    if q in left:
                        left.remove(q)
                        todo.append(q)
            x0, y0 = min(x for x, y in points), min(y for x, y in points)
            x1, y1 = max(x for x, y in points), max(y for x, y in points)
            corner = (x1 < 32 or x0 >= w - 32) and (y1 < 32 or y0 >= h - 32)
            components.append({'pixels': len(points), 'max_alpha': max(pixels[x, y] for x, y in points),
                               'inclusive_bbox': [x0, y0, x1, y1], 'corner_hairline': corner})
        components.sort(key=lambda c: c['inclusive_bbox'])
        selected = [c for c in components if c['corner_hairline']]
        row['images'][filename] = {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(),
                                  'corner_hairline_pixels': sum(c['pixels'] for c in selected),
                                  'corner_hairline_max_alpha': max((c['max_alpha'] for c in selected), default=0),
                                  'all_components': components}
    result['cases'].append(row)
(BASE / 'hairline-audit.json').write_text(json.dumps(result, indent=2) + '\n', encoding='utf8')
print('Recorded four cases; source images and metrics unchanged.')
