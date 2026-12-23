#!/usr/bin/env python3
"""Conservative GLB local-bounds regression for foreground woodland props.

The forest array is intentionally static. Its per-index yaw and uniform scale
are the actual stage Rust transforms; reject a side ornament whose rotated
world AABB overlaps the rectangular playable area. This is not a general
frustum/occlusion test (the browser still verifies camera visibility).
"""
import json
import math
from pathlib import Path
import re
import struct

ROOT = Path(__file__).resolve().parents[1]
STAGE = (ROOT / 'src/samurai/stage.rs').read_text()
DUEL = (ROOT / 'src/samurai/duel.rs').read_text()

def number(name):
    return float(re.search(rf'pub const {name}: f32 = (-?[\d.]+);', DUEL)[1])

bounds = (number('ARENA_HALF_WIDTH'), number('ARENA_Z_MIN'), number('ARENA_Z_MAX'))
start = STAGE.index('for (i, (file, x, z, scale))')
end = STAGE.index('.into_iter()', start)
props = re.findall(r'\("([\w.]+\.glb)",\s*(-?[\d.]+),\s*(-?[\d.]+),\s*(-?[\d.]+)\)', STAGE[start:end])
assert len(props) >= 14, 'forest array not found'
yaw_step = float(re.search(r'with_rotation\(Quat::from_rotation_y\(i as f32 \* ([\d.]+)\)\)', STAGE)[1])
checked = 0
for index, (name, x, z, scale) in enumerate(props):
    x, z, scale = map(float, (x, z, scale))
    # The log and low side ornaments can occlude the fighter from a moving
    # camera. Rear canopy and rear ground props deliberately not asserted.
    if not (name == 'log.glb' or abs(x) > 8 and name in {'fern.glb','stump.glb','pine_swept.glb','spruce.glb'}):
        continue
    raw = (ROOT / 'assets/models/forest' / name).read_bytes()
    model = json.loads(raw[20:20 + struct.unpack_from('<I', raw, 12)[0]])
    assert len(model['nodes']) == 1 and not any(k in model['nodes'][0] for k in ('scale','rotation','translation','matrix','children')), name
    accessors = [model['accessors'][p['attributes']['POSITION']] for m in model['meshes'] for p in m['primitives']]
    local_x = [min(a['min'][0] for a in accessors), max(a['max'][0] for a in accessors)]
    local_z = [min(a['min'][2] for a in accessors), max(a['max'][2] for a in accessors)]
    angle = index * yaw_step
    points = [(x + scale * (math.cos(angle)*lx + math.sin(angle)*lz),
               z + scale * (-math.sin(angle)*lx + math.cos(angle)*lz)) for lx in local_x for lz in local_z]
    min_x, max_x = min(p[0] for p in points), max(p[0] for p in points)
    min_z, max_z = min(p[1] for p in points), max(p[1] for p in points)
    half, lo, hi = bounds
    assert min_x > half or max_x < -half or min_z > hi or max_z < lo, (name, min_x, max_x, min_z, max_z)
    print(f'{name:17s} x[{min_x:.2f},{max_x:.2f}] z[{min_z:.2f},{max_z:.2f}] outside')
    checked += 1
assert checked >= 7, checked
print(f'PASS {checked} foreground woodland props outside playable clamp; static bounds only')
