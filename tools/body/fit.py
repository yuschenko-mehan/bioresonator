"""Fits the MakeHuman mesh to the skin of Acu361 and poses a man and a woman on it."""

import json
import os
import numpy as np
import trimesh
from scipy.spatial import cKDTree
import scipy.sparse as sp
from scipy.sparse.linalg import factorized

A = os.environ["ACU361"].rstrip("/") + "/"
H = os.environ["MAKEHUMAN"].rstrip("/") + "/makehuman/data/"
skin = trimesh.load(A + "data/body/skin.glb", process=False)
Z = list(skin.geometry.values())[0]
Zv = np.array(Z.vertices)
Zf = np.array(Z.faces)
Zn = np.array(Z.vertex_normals)
P = {p["id"]: np.array(p["pos"]) for p in json.load(open(A + "data/points.json"))["points"]}
V = []
F = []
g = ""
for l in open(H + "3dobjs/base.obj"):
    if l.startswith("v "):
        V.append([float(x) for x in l.split()[1:4]])
    elif l.startswith("g "):
        g = l.split()[1]
    elif l.startswith("f ") and g == "body":
        i = [int(t.split("/")[0]) - 1 for t in l.split()[1:]]
        F += [i[:3]] + ([[i[0], i[2], i[3]]] if len(i) == 4 else [])
V = np.array(V)
F = np.array(F)
body = np.unique(F)


def tgt(name):
    d = np.zeros_like(V)
    for l in open(H + "targets/" + name):
        if l[0] in "#\n":
            continue
        a = l.split()
        d[int(a[0])] += [float(x) for x in a[1:4]]
    return d


def person(s):
    v = V.copy()
    for r in ("caucasian", "asian", "african"):
        v += tgt(f"macrodetails/{r}-{s}-young.target") / 3
    v += tgt(f"macrodetails/universal-{s}-young-averagemuscle-averageweight.target")
    if s == "female":
        v += (
            tgt("breast/female-young-averagemuscle-averageweight-averagecup-averagefirmness.target")
            if os.path.exists(
                H + "targets/breast/female-young-averagemuscle-averageweight-averagecup-averagefirmness.target"
            )
            else 0
        )
    return v


M = person("male")
W = person("female")
s = 1709.5 / np.ptp(M[body][:, 1])
M *= s
W *= s
for X in (M, W):
    X[:, 1] -= X[body][:, 1].min()
print("heights", np.ptp(M[body][:, 1]), np.ptp(W[body][:, 1]), "chest z", M[body][:, 2].max(), W[body][:, 2].max())
sk = json.load(open(H + "rigs/default.mhskel"))
wt = json.load(open(H + "rigs/default_weights.mhw"))["weights"]


def J(X, b, e="head"):
    return X[sk["joints"][sk["bones"][b][e]]].mean(0)


FN = ["first", "second", "third", "fourth", "fifth"]
SEG = ["trunk", "neck", "head"] + [
    a + c
    for c in "LR"
    for a in ["uarm1", "uarm2", "larm1", "larm2", "hand"]
    + [f"f{k}{q}" for k in "12345" for q in "123"]
    + ["uleg", "lleg", "foot"]
    + [f"t{k}" for k in "12345"]
]


def seg(b):
    c = "L" if b.endswith(".L") else "R"
    for p, q in (("upperarm01", "uarm1"), ("upperarm02", "uarm2"), ("lowerarm01", "larm1"), ("lowerarm02", "larm2")):
        if b.startswith(p):
            return q + c
    if b.startswith(("wrist", "metacarpal")):
        return "hand" + c
    if b.startswith("finger"):
        return f"f{b[6]}{b[8]}" + c
    if b.startswith("upperleg"):
        return "uleg" + c
    if b.startswith("lowerleg"):
        return "lleg" + c
    if b.startswith("toe"):
        return f"t{b[3]}" + c
    if b.startswith("foot"):
        return "foot" + c
    if b.startswith("neck"):
        return "neck"
    if b.startswith(("spine", "root", "pelvis", "breast", "clavicle", "shoulder")):
        return "trunk"
    return "head"


wm = np.zeros((len(V), len(SEG)))
for b, l in wt.items():
    k = SEG.index(seg(b))
    for i, w in l:
        wm[i, k] += w
wm /= np.maximum(wm.sum(1, keepdims=True), 1e-9)


# joints
def jm(X):
    d = {}
    for c in "LR":
        d["sho" + c] = J(X, "upperarm01." + c)
        d["elb" + c] = J(X, "lowerarm01." + c)
        d["wri" + c] = J(X, "wrist." + c)
        d["kn1" + c] = J(X, "finger3-1." + c)
        d["rad" + c] = J(X, "finger2-1." + c) - J(X, "finger5-1." + c)
        d["hip" + c] = J(X, "upperleg01." + c)
        d["kne" + c] = J(X, "lowerleg01." + c)
        d["ank" + c] = J(X, "foot." + c)
        d["toe" + c] = J(X, "toe3-1." + c)
        for k in "12345":
            for q in "123":
                d[f"f{k}{q}{c}"] = J(X, f"finger{k}-{q}.{c}")
            d[f"f{k}4{c}"] = J(X, f"finger{k}-3.{c}", "tail")
            d[f"t{k}1{c}"] = J(X, f"toe{k}-1.{c}")
            d[f"t{k}4{c}"] = J(X, f"toe{k}-{2 if k == '1' else 3}.{c}", "tail")
    d["root"] = (d["hipL"] + d["hipR"]) / 2
    d["nec"] = J(X, "neck01")
    d["hea"] = J(X, "head")
    d["top"] = np.array([0, X[body][:, 1].max(), d["hea"][2]])
    return d


bones = trimesh.load(A + "data/body/bone.glb", process=False)
bn = {k: np.array(v.vertices) for k, v in bones.geometry.items()}


def find(name):
    return [k for k in bn if name in k.lower()]


def zj():
    d = {}
    for c in "LR":
        k = "." + c.lower()
        hu = bn[[x for x in find("humerus") if x.lower().endswith(k)][0]]
        ti = hu[hu[:, 1] > hu[:, 1].max() - 40]
        d["sho" + c] = ti.mean(0)
        d["elb" + c] = (P["LU5_" + c] + P["LI11_" + c] + P["HT3_" + c] + P["TE10_" + c]) / 4
        d["wri" + c] = (P["PC7_" + c] + P["TE4_" + c]) / 2
        d["kn1" + c] = (P["PC8_" + c] + P["TE3_" + c]) / 2
        d["rad" + c] = P["LI3_" + c] - P["SI3_" + c]
        fe = bn[[x for x in find("femur") if x.lower().endswith(k)][0]]
        hd = fe[(fe[:, 1] > fe[:, 1].max() - 45) & (abs(fe[:, 0]) < abs(fe[:, 0]).min() + 45)]
        d["hip" + c] = hd.mean(0)
        d["kne" + c] = (P["BL40_" + c] + P["ST35_" + c]) / 2
        d["ank" + c] = (P["KI3_" + c] + P["BL60_" + c]) / 2 * [1, 1, 1] + [0, 0, 20]

        def ends(name, ref):
            v = bn[name + k]
            m = v.mean(0)
            ax = np.linalg.svd(v - m, full_matrices=False)[2][0]
            t = (v - m) @ ax
            e = [v[t < t.min() + 3].mean(0), v[t > t.max() - 3].mean(0)]
            return e if np.linalg.norm(e[0] - ref) < np.linalg.norm(e[1] - ref) else e[::-1]

        for n in range(5):
            N = str(n + 1)
            for lim, ref, tag in (("hand", d["wri" + c], "f"), ("foot", d["ank" + c], "t")):
                pr = ends(f"Proximal phalanx of {FN[n]} finger of {lim}", ref)
                di = ends(f"Distal phalanx of {FN[n]} finger of {lim}", ref)
                tip = di[1] + (di[1] - di[0]) / np.linalg.norm(di[1] - di[0]) * 4
                if tag == "t":
                    d["t" + N + "1" + c] = pr[0]
                    d["t" + N + "4" + c] = tip
                    continue
                if n == 0:
                    mc = ends("First metacarpal bone", ref)
                    d["f11" + c], d["f12" + c], d["f13" + c] = mc[0], pr[0], di[0]
                else:
                    d["f" + N + "1" + c], d["f" + N + "2" + c], d["f" + N + "3" + c] = (
                        pr[0],
                        ends(f"Middle phalanx of {FN[n]} finger of {lim}", ref)[0],
                        di[0],
                    )
                d["f" + N + "4" + c] = tip
        d["kn1" + c] = d["f31" + c]
        d["rad" + c] = d["f21" + c] - d["f51" + c]
        d["toe" + c] = d["t31" + c]
    d["root"] = (d["hipL"] + d["hipR"]) / 2
    d["nec"] = (P["GV14_M"] + P["CV22_M"]) / 2
    d["hea"] = (P["GV16_M"] + P["CV23_M"]) / 2
    d["top"] = np.array([0, 1709.5, d["hea"][2]])
    return d


jM, jW, jZ = jm(M), jm(W), zj()
u = lambda a: a / np.linalg.norm(a)


def frame(a, b):
    x = u(a)
    y = u(b - x * (b @ x))
    return np.stack([x, y, np.cross(x, y)], 1)


AX = {"trunk": ("root", "nec"), "neck": ("nec", "hea"), "head": ("hea", "top")}
TW = {"uarm1": 0, "uarm2": 0.25, "larm1": 0.6, "larm2": 0.9}
for c in "LR":
    AX.update(
        {
            "uarm1" + c: ("sho" + c, "elb" + c),
            "uarm2" + c: ("sho" + c, "elb" + c),
            "larm1" + c: ("elb" + c, "wri" + c),
            "larm2" + c: ("elb" + c, "wri" + c),
            "hand" + c: ("wri" + c, "kn1" + c),
        }
    )
    for k in "12345":
        for q in "123":
            AX[f"f{k}{q}{c}"] = (f"f{k}{q}{c}", f"f{k}{int(q) + 1}{c}")
    AX.update(
        {"uleg" + c: ("hip" + c, "kne" + c), "lleg" + c: ("kne" + c, "ank" + c), "foot" + c: ("ank" + c, "toe" + c)}
    )
    AX.update({f"t{k}{c}": (f"t{k}1{c}", f"t{k}4{c}") for k in "12345"})
from scipy.spatial.transform import Rotation as Ro


def rot(n, j=None):
    j = j or jM
    a, b = AX[n]
    c = n[-1]
    p, q = u(j[b] - j[a]), u(jZ[b] - jZ[a])
    if n in ("trunk", "neck", "head") or n[1:4] == "leg":
        se = (np.array([0, 0, 1.0]),) * 2
    elif n[0] == "t" or n[:4] == "foot":
        se = (np.array([0, 1.0, 0]),) * 2
    else:
        se = (j["rad" + c], jZ["rad" + c])
    full = frame(q, se[1]) @ frame(p, se[0]).T
    if n[:-1] not in TW:
        return full
    ax = np.cross(p, q)
    mn = Ro.from_rotvec(u(ax) * np.arccos(p @ q)).as_matrix()
    r = full @ mn.T
    an = Ro.from_matrix(r).as_rotvec() @ q
    return Ro.from_rotvec(q * an * TW[n[:-1]]).as_matrix() @ mn


R = {n: rot(n) for n in AX}
RW = {n: rot(n, jW) for n in AX}


def skinned(X, T):
    out = np.zeros_like(X)
    for k, n in enumerate(SEG):
        r, o, q = T[n]
        out += wm[:, k : k + 1] * ((X - o) @ r.T + q)
    return out


# male onto the atlas: each segment stretched to fit
T = {}
for n, (a, b) in AX.items():
    f = np.linalg.norm(jZ[b] - jZ[a]) / np.linalg.norm(jM[b] - jM[a])
    T[n] = (R[n] * f, jM[a], jZ[a])
# trunk: match width of shoulders by an affine map
fit = skinned(M, T)


# both bodies in the atlas pose with own proportions
def posed(X, j, extra=0, R=R):
    T = {}
    q = {"root": np.array([0, 0, 0.0])}
    for n in AX:
        a, b = AX[n]
        r = R[n]
        if a not in q:
            c = n[-1]
            p, l = (
                ("wri" + c, "hand" + c)
                if n[0] == "f"
                else ("ank" + c, "foot" + c)
                if n[0] == "t"
                else ("root", "trunk")
            )
            q[a] = q[p] + T[l][0] @ (j[a] - j[p])
        if (n[1:4] == "arm" or n[:4] == "hand" or n[0] == "f" and n[1] in "12345") and extra:
            t = np.radians(extra) * (1 if n[-1] == "L" else -1)
            r = np.array([[np.cos(t), -np.sin(t), 0], [np.sin(t), np.cos(t), 0], [0, 0, 1]]) @ r
        T[n] = (r, j[a], q[a])
        q.setdefault(b, q[a] + r @ (j[b] - j[a]))
    o = skinned(X, T)
    return o


EX = 3.0
Mp, Wp = posed(M, jM), posed(W, jW, EX, RW)
for X in (Mp, Wp):
    X[:, 1] -= X[body][:, 1].min()
D = Wp - Mp
# non-rigid registration of `fit` to the atlas skin
n = len(V)
E = np.unique(np.sort(np.vstack([F[:, [0, 1]], F[:, [1, 2]], F[:, [0, 2]]]), 1), axis=0)


def lap(n, E):
    a = sp.coo_matrix((np.ones(len(E)), (E[:, 0], E[:, 1])), shape=(n, n))
    a = (a + a.T).tocsr()
    d = np.array(a.sum(1)).ravel()
    return sp.diags(d) - a


def peak(name, c, near=None):
    d = np.linalg.norm(tgt(name), axis=1) * np.isin(np.arange(n), body)
    if c:
        d *= M[:, 0] * c > 0
    i = d > d.max() * 0.8
    m = M[i].mean(0)
    return int(np.flatnonzero(i)[np.argmin(np.linalg.norm(M[i] - m, axis=1))])


MY = (-17, -50)
LM = []
for c, z in ((1, "L"), (-1, "R")):
    e = "l" if c > 0 else "r"
    for k in (1, 2):
        i = peak(f"eyes/{e}-eye-corner{k}-up.target", c)
        LM.append((i, None, z, k))
a = abs(M[LM[0][0], 0]) < abs(M[LM[1][0], 0])
LM = [(i, P[("BL1_" if (k == 1) == a else "GB1_") + z]) for i, _, z, k in LM]
for c, z in ((1, "L"), (-1, "R")):
    LM.append((peak("breast/nipple-point-incr.target", c), P["ST17_" + z]))
    hv = body[(wm[body, 2] > 0.5)]
    ma = tgt("mouth/mouth-scale-horiz-incr.target")[:, 0] * c
    cz = M[body[(wm[body, 2] > 0.9) & (abs(M[body, 0]) < 3)]]
    cz = cz[np.argmax(cz[:, 2])]
    cq = np.flatnonzero((ma > ma.max() * 0.8) & np.isin(np.arange(n), body) & (M[:, 2] > cz[2] - 75))
    i = int(cq[np.argmin(abs(M[cq, 1] - cz[1] + 29) - 0.3 * abs(M[cq, 0]))])
    LM.append((i, P["ST4_" + z] - np.array([c * 10, 0, 0])))
LM.append((peak("stomach/stomach-navel-in.target", 0), P["CV8_M"]))
hd = body[(wm[body, 2] > 0.9) & (abs(M[body, 0]) < 3)]
i = int(hd[np.argmax(M[hd, 2])])
LM.append((i, P["GV25_M"]))
ml = body[(abs(M[body, 0]) < 0.6) & (M[body, 1] > M[i, 1] - 75) & (M[body, 1] < M[i, 1] - 8)]
ml = ml[M[ml, 2] > M[i, 2] - 38]
ml = ml[np.argsort(-M[ml, 1])]
for c, y in (("GV26_M", MY[0]), ("CV24_M", MY[1])):
    q = ml[np.argmin(abs(M[ml, 1] - M[i, 1] - y))]
    LM.append((q, P[c]))
NT = M[i].copy()
mm = trimesh.Trimesh(M, F, process=False)
vn = mm.vertex_normals
h = body[M[body, 1] > jM["nec"][1] + 20]
# mouth and eye sockets: the ray along the normal meets the body again
ins = np.zeros(n, bool)
hit = mm.ray.intersects_any(M[h] + vn[h] * 0.3, vn[h])
hx = M[h]
ins[h[hit]] = True
ear = np.abs(M[:, 0]) > 60
ins &= ~ear
out = np.zeros(n, bool)
out[body] = 1
out &= ~ins
print("inner", ins.sum())
ec = [J(M, "eye.L"), J(M, "eye.R")]
mc = (M[LM[5][0]] + M[LM[7][0]]) / 2
for q, r in ((ec[0], 26), (ec[1], 26), (mc + [0, 0, 10], 30), (NT - [0, 0, 8], 32)):
    out &= ~(np.linalg.norm(M - q, axis=1) < r)
li = np.array([i for i, _ in LM])
lp = np.array([p for _, p in LM])
L = lap(n, E)
tree = cKDTree(Zv)
cur = fit.copy()
for it, lam in enumerate([60, 40, 25, 15, 8, 4, 3]):
    nm = trimesh.Trimesh(cur, F, process=False).vertex_normals
    d, i = tree.query(cur, k=12)
    best = np.argmax(np.einsum("nkj,nj->nk", Zn[i], nm) - d / 60, 1)
    j = i[np.arange(n), best]
    ok = (np.einsum("nj,nj->n", Zn[j], nm) > 0.5) & (np.linalg.norm(Zv[j] - cur, axis=1) < 70)
    m = out * ok * 1.0
    Zj = Zv[j].copy()
    Zj[li] = lp
    m[li] = 8
    solve = factorized((sp.diags(m + 1e-6) + lam * L).tocsc())
    step = np.stack([solve(m * (Zj - cur)[:, k]) for k in range(3)], 1)
    cur = cur + step
    print(it, int(m.sum()), "mean dist", np.linalg.norm(Zv[j] - cur, axis=1)[m > 0].mean().round(1))
