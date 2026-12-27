"""Builds app/assets/body.bin: two bodies on one mesh, 361 points and 14 meridians.
Input: Acu361 (CC BY-SA 4.0) and MakeHuman assets (CC0), registered by fit.py."""

import json
import struct
import numpy as np
import trimesh
import trimesh.proximity as px
import fit as B

A = B.A + "data/"
man, W = B.cur, B.Wp
P = json.load(open(A + "points.json"))["points"]
F = B.F[~B.ins[B.F].all(1)]
mM = trimesh.Trimesh(man, F, process=False)
mW = trimesh.Trimesh(W, F, process=False)


def carry(q):
    c, d, t = px.closest_point(mM, q)
    b = trimesh.triangles.points_to_barycentric(mM.triangles[t], c)
    return c, np.einsum("nk,nkj->nj", b, W[F[t]]), d, t, b


q = np.array([p["pos"] for p in P])
c, f, d, t, b = carry(q)
ix = {p["id"]: i for i, p in enumerate(P)}
mid = lambda X, *k: np.mean([X[ix[i]] for i in k], 0)
SEG = []
for s in "LR":
    z = "_" + s
    for n, a, e in (
        (["lleg"], ("KI3", "BL60"), ("SP9", "GB34")),
        (["uleg"], ("BL40", "ST35"), ("BL36", "ST31")),
        (["larm1", "larm2"], ("PC7", "TE4"), ("PC3", "LI11")),
        (["uarm1", "uarm2"], ("PC3", "LI11"), ("LI15", "TE14")),
    ):
        a = [i + z for i in a]
        e = [i + z for i in e]
        SEG.append(([B.SEG.index(k + s) for k in n], mid(c, *a), mid(c, *e), mid(f, *a), mid(f, *e)))


def even(cm, fw, t, b):
    """Keep every point at the same share of the limb in both bodies (cun are shares)."""
    fw = fw.copy()
    w = np.einsum("nk,nkj->nj", b, B.wm[F[t]])
    new = fw.copy()
    mv = np.zeros(len(fw), bool)
    for k, a, e, a2, e2 in SEG:
        in_ = w[:, k].sum(1) > 0.5
        u = e - a
        v = e2 - a2
        tm = (cm - a) @ u / (u @ u)
        tf = (fw - a2) @ v / (v @ v)
        g = in_ & (tm > 0.04) & (tm < 0.96)
        new[g] += (tm - tf)[g, None] * v
        mv |= g
    if mv.any():
        # back onto the skin, without jumping to the other leg
        r, _, _ = px.closest_point(mW, new[mv])
        new[mv] = r
    # the trunk: level with the midline points, and the same share of the width
    if MID is not None:
        g = (
            (w[:, B.SEG.index("trunk")] > 0.5)
            & (abs(cm[:, 0]) < 100)
            & (cm[:, 1] > MID[0][0][0])
            & (cm[:, 1] < MID[0][0][-1])
        )
        for i in np.flatnonzero(g):
            front = cm[i, 2] > 0
            ym, yf = MID[0 if front else 1]
            o = np.array([[cm[i, 0] * 0.87, np.interp(cm[i, 1], ym, yf), 500 if front else -500]])
            h, _, _ = mW.ray.intersects_location(o, [[0, 0, -1 if front else 1]])
            if len(h):
                new[i] = h[np.argmax(h[:, 2]) if front else np.argmin(h[:, 2])]
    return new


MID = None
col = lambda X, m, r: np.array([X[ix[f"{m}{i}_M"]][1] for i in r])
MID = [
    (col(c, "CV", range(2, 23)), col(f, "CV", range(2, 23))),
    (col(c, "GV", range(2, 14)), col(f, "GV", range(2, 14))),
]
f = even(c, f, t, b)


def share(a, e, x, n):
    r = []
    for X in (q, c, f):
        u = X[ix[e]] - X[ix[a]]
        r.append(round(float((X[ix[x]] - X[ix[a]]) @ u / (u @ u)), 3))
    print(x, "share", r, "standard", round(n, 3))


if __name__ == "__main__":
    print("distance to atlas mean %.1f max %.1f mm" % (d.mean(), d.max()))
    for a in (
        ("PC7_L", "PC3_L", "PC6_L", 2 / 12),
        ("KI3_L", "SP9_L", "SP6_L", 3 / 13),
        ("TE4_L", "TE10_L", "TE5_L", 2 / 13),
        ("ST35_L", "ST41_L", "ST36_L", 3 / 16),
        ("CV8_M", "CV2_M", "CV4_M", 3 / 5),
        ("CV16_M", "CV8_M", "CV12_M", 0.5),
        ("BL40_L", "BL60_L", "BL57_L", 0.5),
        ("BL40_L", "BL36_L", "BL37_L", 8 / 14),
    ):
        share(*a)
    F_ = B.F
    used = np.unique(F_)
    re = np.full(len(man), -1)
    re[used] = np.arange(len(used))
    vm, vw, tr = man[used], W[used], re[F_]
    arm = B.wm[used][
        :, [i for i, n in enumerate(B.SEG) if n[:4] in ("uarm", "larm", "hand") or n[0] == "f" and n[1].isdigit()]
    ].sum(1)
    x, y = np.abs(vm[:, 0]), vm[:, 1]
    sh = np.minimum(y - 700, 925 - y)
    sh = np.where(arm > 0.3, -90, sh)
    band = np.minimum(y - 1205, 1335 - y)
    strap = np.minimum(16 - np.abs(x - 88), np.minimum(y - 1300, 1500 - y))
    top = np.maximum(band, strap)
    top = np.where(arm > 0.45, -90, top)
    gm = np.clip(sh, -90, 90)
    gw = np.clip(np.maximum(sh, top), -90, 90)
    S = trimesh.creation.uv_sphere(radius=1, count=[14, 20])
    sv, sf = np.array(S.vertices), np.array(S.faces)
    iris = np.where(sv[:, 2] > 0.86, -127, -128)
    for s in "LR":
        tr = np.vstack([tr, sf + len(vm)])
        out = []
        for X in (c, f):
            a, e = X[ix["BL1_" + s]], X[ix["GB1_" + s]]
            r = 11.5
            out.append(sv * r + [(a[0] + e[0]) / 2, (a[1] + e[1]) / 2 + 1, max(a[2], e[2]) - 7.5])
        vm = np.vstack([vm, out[0]])
        vw = np.vstack([vw, out[1]])
        gm = np.append(gm, iris)
        gw = np.append(gw, iris)
    lines = [
        (k, g)
        for k, m in json.load(open(A + "meridians.json"))["meridians"].items()
        for gs in m["lines"].values()
        for g in gs
    ]
    L = []
    for code, g in lines:
        p = np.array(g["points"])
        p = p[np.unique(np.r_[0 : len(p) : 4, len(p) - 1])]
        a, z, _, t_, b_ = carry(p)
        L.append((code, a, even(a, z, t_, b_)))
    i16 = lambda a: np.clip(np.round(a * 10), -32768, 32767).astype("<i2").tobytes()
    o = (
        struct.pack("<HH", len(vm), len(tr))
        + tr.astype("<u2").tobytes()
        + i16(vm)
        + i16(vw)
        + gm.astype("i1").tobytes()
        + gw.astype("i1").tobytes()
    )
    MER = ["LU", "LI", "ST", "SP", "HT", "SI", "BL", "KI", "PC", "TE", "GB", "LR", "GV", "CV"]
    sel = [i for i, p in enumerate(P) if p["side"] != "R"]
    sel.sort(key=lambda i: (MER.index(P[i]["meridian"]), P[i]["index"]))
    assert len(sel) == 361
    o += b"".join(i16(c[i]) + i16(f[i]) for i in sel)

    def facing(m, X, at):
        u = np.unique(F)
        n = m.vertex_normals[u]
        d = ((at[:, None] - X[u][None]) ** 2).sum(2)
        w = np.exp(-d / 200) * (d < 900)
        r = w @ n
        return r / np.linalg.norm(r, axis=1, keepdims=True)

    N = [np.round(facing(m, X, at[sel]) * 127).astype("i1") for m, X, at in ((mM, man, c), (mW, W, f))]
    o += N[0].tobytes() + N[1].tobytes()
    o += struct.pack("<H", len(L)) + b"".join(
        struct.pack("<BB", MER.index(k), len(a)) + i16(a) + i16(z) for k, a, z in L
    )
    open("body.bin", "wb").write(o)
    print("verts", len(vm), "tris", len(tr), "line pts", sum(len(a) for _, a, _ in L), "bytes", len(o))
    json.dump(
        [
            (P[i]["code"], P[i]["name_pinyin"], P[i]["name_zh"], P[i]["nearest_bone"], P[i]["bone_distance_mm"])
            for i in sel
        ],
        open("codes.json", "w"),
        ensure_ascii=False,
    )
