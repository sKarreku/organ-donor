"""mkbadges.py <folder with the cars' badge sheets (texdump)> <mkneed.pkl: maker -> its logo in the menu's pictures> <out.json>
What the setup needs to know to make the badge pictures itself (src/badge.rs): which of the game's pictures, where on them, the outline as an ellipse where it is one, the few flat colours. Worked out with gen_badges.py's own functions."""
import json, os, pickle, sys
import cv2, numpy as np
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'gen'))
import gen_badges as G
sheets, need, out = sys.argv[1:4]; key = lambda k: next(f[:16] for f in os.listdir(sheets) if f.startswith(k)); R = dict(cars=[], makers=[])
for name, (ca, cr, at) in G.B.items():
    A, r = np.asarray(G.find(sheets, ca)), np.asarray(G.find(sheets, cr)); h, w = r.shape[:2]; me, oval = G.badge(r, at); px, py = int(at[0] * w), int(at[1] * h); thr = 0
    if len(at) == 2:
        first = None
        for t in (7, 12, 18, 26, 36, 48):
            _, l = cv2.connectedComponents(G.raised(r, t).astype(np.uint8), connectivity=8)
            if not l[py, px]: break
            m = l == l[py, px]
            if first is not None and m.sum() < .955 * first.sum(): break
            first = m if first is None else first; thr = t
    inside = cv2.resize(me.astype(np.uint8), A.shape[1::-1], interpolation=cv2.INTER_NEAREST) > 0
    q, c = np.unique(A.reshape(-1, 3) // 4, axis=0, return_counts=True); ground = np.median(A.reshape(-1, 3)[(A.reshape(-1, 3) // 4 == q[c.argmax()]).all(1)], 0)
    by, bx = np.where(inside); y0, y1, x0, x1 = max(by.min() - 4, 0), by.max() + 5, max(bx.min() - 4, 0), bx.max() + 5
    pal, flat = G.flat_colours(A[y0:y1, x0:x1], inside[y0:y1, x0:x1]); metal = [i for i, c in enumerate(pal) if np.linalg.norm(c - ground) < 26]
    if not metal: pal = np.vstack([pal, ground[None]]).astype(np.float32); metal = [len(pal) - 1]
    R['cars'].append(dict(name=name + '_badge', colours=key(ca), relief=key(cr), at=[px, py], thr=thr, disc=[at[0] * w, at[1] * h, at[2] * w] if len(at) > 2 else None, oval=[*map(float, oval[0]), *map(float, oval[1]), float(oval[2])] if oval else None, palette=[[float(v) for v in p] for p in pal], metal=[int(i) for i in metal], hair=[255, 255, 255] if name == '60D20B39' else None))
X = pickle.load(open(need, 'rb')); R['makers'] = [dict(name='%08X' % k, logo=v[0][:16]) for k, v in sorted(X.items())]      # (all of them: the pop-up and the menu's head draw the plain logo, also where the cars wear a badge)
json.dump(R, open(out, 'w'), indent=0); print(len(R['cars']), 'badges of cars,', len(R['makers']), 'logos,', sum(1 for c in R['cars'] if c['oval']), 'ellipses, colours', sorted(len(c['palette']) for c in R['cars']))
