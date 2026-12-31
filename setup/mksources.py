"""mksources.py <eng folder of the model scripts> <all-paths.txt> <pack stream folder> <out.json>: which of the game's files each of our engines came from, how its places were moved (exactly the numbers the scripts used), what files belong to it"""
import glob, json, os, pickle, re, sys
eng, paths, pack, out = sys.argv[1:5]; J = json.load(open(eng + '/intakes.json')); names = set(J) | {f[:-4] for f in os.listdir(eng + '/cars')}
have = {}
for l in open(paths, encoding='utf-8', errors='replace'):
    l = l.strip(); b = l.rsplit('/', 1)[-1]
    if b.endswith(('.zft', '.zdr', '.ztyp')): have.setdefault(b, l)
def path(l):      # archives and entry, as setup reads them
    p, cur = [], []
    for x in l.split('/'):
        cur.append(x)
        if x.endswith('.rpf'): p.append('/'.join(cur)); cur = []
    b, e = os.path.splitext('/'.join(cur)); return p + [b], e[1:]
F = {}
for f in sorted(os.listdir(pack)):
    m = re.match(r'dl_engine_(.+)\.zdr$', f)
    if m: c = max((n for n in names if m[1] == n or m[1].startswith(n + '_')), key=len); F.setdefault(c, []).append(f)
R = {}
for c, files in F.items():
    pk = eng + '/cars/%s.pkl' % c; r = pickle.load(open(pk, 'rb')) if os.path.exists(pk) else None; src = []; q = eng + '/maps/%s.don2' % c; q = pickle.load(open(q, 'rb')) if os.path.exists(q) else None
    l = have.get(c + '_hi.zft') or have.get(c + '.zft')
    if l and r: p, e = path(l); src.append(dict(path=p, ext=e, add=[-float(v) for v in r['origin']]))
    B = {b[0].lower(): b for b in r['bones']} if r else {}
    for g in sorted(glob.glob(eng + '/parts/%s+*.part' % c)):
        k = pickle.load(open(g, 'rb')); m = os.path.basename(g)[len(c) + 1:-5]; l = next((have[n] for n in (m + '_hi.zft', m + '_hi.zdr', m + '.zft', m + '.zdr') if n in have), None); b = B[k['bone'].lower()]
        if l is None: print(c, m, 'NOT FOUND'); continue
        p, e = path(l); src.append(dict(path=p, ext=e, add=[float(x) - float(o) for x, o in zip(b[3], r['origin'])]))
    sq = [[float(q['z0']), float(q['G'])]] if q and q.get('G') else []; i = eng + '/out/info/dl_engine_%s_s.json' % c      # (the versions with turbos: pressed together by what stands there)
    if os.path.exists(i): i = json.load(open(i)); i = [float(i['z0']), float(i['G'])]; i in sq or sq.append(i)
    R[c] = dict(files=files, src=src, sq=sq)
rest = [f for f in sorted(os.listdir(pack)) if not f.startswith('dl_engine_')]; p, e = path(have['am_ld_icons.ztyp']) if 'am_ld_icons.ztyp' in have else (['levels.rpf', 'levels/americas/props/level_design/am_ld_icons_metadata.rpf', 'am_ld_icons'], 'ztyp')
R['+list'] = dict(files=[f for f in rest if f.endswith('.ztyp')], src=[dict(path=p, ext=e, add=[0., 0., 0.])], sq=[]); R['+turbos'] = dict(files=[f for f in rest if not f.endswith('.ztyp')], src=[], sq=[])
json.dump(R, open(out, 'w'), indent=0); print(len(R), 'families,', sum(len(v['files']) for v in R.values()), 'files; without a source:', [c for c in R if not R[c]['src']], '; with parts', sum(len(v['src']) > 1 for v in R.values()), '; not squeezed', [c for c in R if not R[c]['sq']][:12])
