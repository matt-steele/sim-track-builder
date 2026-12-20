"""Forest circuit ("Hollow Pines"): writes the .stbtrack for env-3 from layout spec.json.
Usage: build.py <out.stbtrack>"""
import json, math, sys, copy
from geom import walk
from layout import build, START, W
LAP_ELEV_BASE_M = 22.0
BASE = json.load(open('/mnt/project-files/blender-packets/larkspur-v2-2026-12-18/larkspur_downs.stbtrack'))
sp = json.load(open('spec.json')); els = build(sp); ids = [e['id'] for e in els]
pts = walk(START, els, step=0.5); LAP = pts[-1][3]
span = {}
for x, y, h, s, eid in pts[1:]:
    span.setdefault(eid, [s - 0.5, s])[1] = s
def st(s):
    s %= LAP
    for eid in ids:
        a, b = span[eid]
        if a <= s <= b + 1e-9: return {'element': eid, 'fraction': round((s - a) / (b - a), 6)}
    return {'element': ids[-1], 'fraction': 1.0}
def sof(eid, f): a, b = span[eid]; return a + (b - a) * f
corners = [e for e in els if e['kind'] == 'corner']; idx = {e['id']: i for i, e in enumerate(els)}
sc = {'format': 'stb-track', 'version': 2, 'track': {'closed': True, 'elements': els, 'start': START}}
# rolling forest relief, closed over the lap
def hgt(s):
    t = 2 * math.pi * s / LAP
    return LAP_ELEV_BASE_M + 9 * math.sin(2 * t + 0.6) + 5 * math.sin(5 * t + 1.9) + 2.5 * math.sin(9 * t)
sc['elevationPoints'] = [{'element': st(s)['element'], 'fraction': st(s)['fraction'], 'id': f'h{k+1}',
    'leftM': round(hgt(s), 2), 'rightM': round(hgt(s), 2), 'linked': True} for k, s in enumerate(range(0, int(LAP) - 40, 90))]
sc['profileSlices'] = [{'element': c['id'], 'fraction': 0.0, 'id': f'v{i+1}', 'pivot': 'centre',
    'points': [{'h': 0.05 if c['direction'] == 'right' else -0.05, 'u': -1.0}, {'h': -0.05 if c['direction'] == 'right' else 0.05, 'u': 1.0}]}
    for i, c in enumerate(c for c in corners if c['turnDeg'] >= 50)]
names = {'Fern Gate': 1, 'Moss Esses': 4, 'Hollow Bend': 6, 'Redwood Hairpin': 8, 'Cathedral': 11, 'Fallen Log': 13,
         'Canopy Drop': 18, 'Mist Corner': 20, 'Kingfisher': 23, 'Last Glade': 25}
sc['cornerNames'] = {f'e{i+1}': n for n, i in names.items()}
# kerbs on every corner of 40 degrees or more, apex side
kerbs = []
for c in corners:
    if c['turnDeg'] < 40: continue
    side = 'right' if c['direction'] == 'right' else 'left'
    kerbs.append({'end': {'element': c['id'], 'fraction': 0.75}, 'heightM': 0.05, 'id': f'k{len(kerbs)+1}',
                  'profile': 'rounded', 'side': side, 'start': {'element': c['id'], 'fraction': 0.25}, 'widthM': 1.2})
sc['kerbs'] = kerbs
# off-track areas: grass verge both sides all round, gravel traps outside the tight corners
VERGE_M, CH = 8.0, 40
SF, CF = [0.1, 0.5, 0.9], [0.1, 0.3, 0.5, 0.7, 0.9]
def pts_for(e, off): return [{'at': {'element': e['id'], 'fraction': f}, 'heightOffsetM': 0.0, 'offsetM': off} for f in (SF if e['kind'] == 'straight' else CF)]
areas = []
for side, first in (('left', 0), ('right', 1)):
    i = first
    while True:
        j, n = i, 0
        while j < len(els) and n + len(pts_for(els[j], VERGE_M)) <= CH: n += len(pts_for(els[j], VERGE_M)); j += 1
        areas.append({'id': '', 'layer': 0, 'name': f'Grass verge {side} {len(areas)+1}', 'surface': 'grass', 'road': 'track', 'side': side,
            'points': [p for e in els[i:j] for p in pts_for(e, VERGE_M)], 'start': {'element': els[i]['id'], 'fraction': 0.0}, 'end': {'element': els[j-1]['id'], 'fraction': 1.0}})
        if j >= len(els): break
        i = j
for c in corners:
    if c['turnDeg'] < 60: continue
    nxt = els[idx[c['id']] + 1] if idx[c['id']] + 1 < len(els) else els[0]
    side = 'left' if c['direction'] == 'right' else 'right'
    pp = [{'at': {'element': c['id'], 'fraction': f}, 'heightOffsetM': 0.0, 'offsetM': 16.0} for f in (0.55, 0.65, 0.75, 0.85, 0.95)]
    pp.append({'at': {'element': nxt['id'], 'fraction': round(min(0.4, 10 / nxt['lengthM']), 4)}, 'heightOffsetM': 0.0, 'offsetM': 16.0})
    areas.append({'id': '', 'layer': 0, 'name': f'Gravel trap {c["id"]}', 'surface': 'gravel', 'road': 'track', 'side': side, 'points': pp,
        'start': {'element': c['id'], 'fraction': 0.25}, 'end': {'element': nxt['id'], 'fraction': round(min(0.5, 30 / nxt['lengthM']), 6)}})
for k, a in enumerate(areas): a['id'] = f'a{k+1}'; a['layer'] = k + 1
sc['runoffAreas'] = areas
# walls: armco on the outside of the tight corners, concrete along the start straight
walls = []
def wall(kind, h, off, side, a, fa, b, fb): walls.append({'id': f'w{len(walls)+1}', 'kind': kind, 'heightM': h, 'offsetM': off, 'side': side, 'start': {'element': a, 'fraction': fa}, 'end': {'element': b, 'fraction': fb}})
for c in corners:
    if c['turnDeg'] >= 70: wall('armco', 0.75, 20.0, 'left' if c['direction'] == 'right' else 'right', c['id'], 0.1, c['id'], 0.95)
wall('concrete', 1.0, 3.0, 'left', ids[-1], 0.0, 'e1', 0.8)
sc['walls'] = walls
# trees: dense mixed conifer and broadleaf forest both sides, skipping the pit-side start straight stretch
MIX = {'broadleaf': 0.4, 'cypress': 0.03, 'pine': 0.5, 'shrub': 0.07}
UNDER = {'broadleaf': 0.1, 'cypress': 0.0, 'pine': 0.05, 'shrub': 0.85}
CANOPY_SCALES = [0.85, 1.25, 1.0, 1.4, 0.9]   # per-band height variety so the canopy line is not a slab
bands, n = [], 0
for side in ('left', 'right'):
    for g, (a, b) in enumerate([(0, 6), (6, 12), (12, 18), (18, 24), (24, 27)]):
        hi = min(b, len(els) - 1)
        first = 0.0 if not (side == 'left' and a == 0) else 0.55
        # canopy band set back from the road, with its own height scale and density
        n += 1
        bands.append({'id': f't{n}', 'side': side, 'start': {'element': ids[a], 'fraction': first}, 'end': {'element': ids[hi], 'fraction': 1.0},
            'fromRoadM': 24.0 + 3.0 * (g % 3), 'depthM': 90.0, 'densityPerHa': 255.0 + 25.0 * (g % 3), 'minSpacingM': 4.0, 'clearM': 10.0,
            'mix': MIX, 'heightScale': CANOPY_SCALES[(g + (2 if side == 'right' else 0)) % 5], 'seed': 300 + n})
        # low understory of shrubs and saplings close to the verge
        n += 1
        bands.append({'id': f't{n}', 'side': side, 'start': {'element': ids[a], 'fraction': first}, 'end': {'element': ids[hi], 'fraction': 1.0},
            'fromRoadM': 14.0, 'depthM': 30.0, 'densityPerHa': 380.0, 'minSpacingM': 2.4, 'clearM': 6.0,
            'mix': UNDER, 'heightScale': 0.6, 'seed': 500 + n})
sc['treeBands'] = bands
for k in ('grid', 'pitLane', 'sectorLines'): sc[k] = copy.deepcopy(BASE['scenario'][k])
sc['sectorLines'] = [{'at': st(LAP / 3), 'id': 's1'}, {'at': st(2 * LAP / 3), 'id': 's2'}]
sc['structures'] = [{'id': f's{k+1}', 'kind': 'grandstand', 'x': x, 'z': -20.5, 'rotationDeg': 180.0, 'widthM': 36.0, 'depthM': 12.0,
                     'heightM': 7.0, 'collides': True, 'onRoad': False} for k, x in enumerate([150.0, 200.0])]
sc['sky'] = {'cloudCover': 0.45, 'date': {'day': 10, 'month': 10, 'year': 2026}, 'haze': 0.35, 'location': {'latitudeDeg': 46.0, 'longitudeDeg': -123.5},
             'northDeg': 0.0, 'timeH': 7.6, 'utcOffsetH': -7.0, 'weather': 'scatteredCloud', 'hdri': 'sunset'}
sc['terrainRelief'] = {'featureM': 140.0, 'heightM': 22.0, 'roughness': 0.55, 'seed': 77}
sc['groundMaterial'] = 'lawn'
sc['groundColour'] = '66742f'   # olive forest floor instead of minty lawn
# look: post-processing for the stbg manifest (lighting.post); keys listed in docs/stbg/0.2.0/FORMAT.md
sc['look'] = {'post': {'exposure_ev': -0.2, 'tonemap': 'agx', 'sun_energy': 1.3, 'ambient_energy': 1.6, 'ambient_color': [0.5, 0.55, 0.55], 'ambient_sky_contribution': 0.6, 'shadow_distance_m': 50.0,
    'ssao_intensity': 0.0, 'ssao_radius_m': 1.2, 'glow_intensity': 0.25, 'glow_threshold': 1.1,
    'fog_aerial_perspective': 0.1, 'saturation': 1.12, 'contrast': 1.06, 'instance_cull_m': 230.0,
    'sky_top_color': [0.22, 0.46, 0.9], 'sky_horizon_color': [0.74, 0.8, 0.86], 'ground_horizon_color': [0.34, 0.42, 0.26],
    'sun_color': [1.0, 0.92, 0.78], 'sky_cloud_cover': 0.4, 'sun_disc_deg': 1.2, 'fog_sky_affect': 0.12},
    'fog': {'density': 0.0003, 'color': [0.7, 0.78, 0.76]}, 'ground': {'tint': [0.42, 0.46, 0.27], 'horizon_strength': 0.5, 'shader_classes': ['terrain', 'grass']}}
sc['trackDetails'] = {'author': 'Sim Track Builder overnight loop', 'city': 'Hollow Pines', 'country': 'Fictional', 'displayName': 'Hollow Pines Circuit',
    'exportId': 'hollow_pines', 'noBoundaryWall': False, 'tags': ['circuit', 'forest', 'original'], 'version': '1.0',
    'description': 'A dense conifer and broadleaf forest circuit of two miles: a long start straight, a flowing esses section, a hairpin and a plunge through the pines.'}
doc = {'assets': {}, 'createdAt': '2026-12-20T06:00:00.000Z', 'format': 'stb-file', 'kind': 'track', 'name': 'hollow_pines', 'scenario': sc, 'version': 1}
json.dump(doc, open(sys.argv[1], 'w'), indent=1)
print('lap', round(LAP), 'areas', len(areas), 'walls', len(walls), 'bands', len(bands), 'elev pts', len(sc['elevationPoints']))
