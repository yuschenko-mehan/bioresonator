"""Slides the woman's points that came out over the limit back to their share of the way.

The man's points stay as the atlas has them. The woman's were carried over by
export.py, and putting them back on the skin shifted a few. Run after export.py.
"""

import numpy as np

from check import ALONG, ASSETS, LIMIT_CUN, MODELS, SKIN, TRIANGLES, codes, raw, start

woman = MODELS["woman"]
corners = SKIN["woman"][TRIANGLES]
out = bytearray(raw)


def onto_skin(q):
    """Nearest place on the triangles around q."""
    near = corners[np.linalg.norm(corners.mean(1) - q, axis=1) < 60]
    share = np.stack(np.meshgrid(*[np.linspace(0, 1, 21)] * 2), -1).reshape(-1, 2)
    share = share[share.sum(1) <= 1]
    places = near[:, :1] + np.einsum("sk,tkj->tsj", share, near[:, 1:] - near[:, :1])
    places = places.reshape(-1, 3)
    return places[np.argmin(np.linalg.norm(places - q, axis=1))]


for a, b, total, points in ALONG:
    axis = woman[b] - woman[a]
    for code, cun in points.items():
        # A few rounds, because the skin is not parallel to the axis.
        for _ in range(6):
            error = (woman[code] - woman[a]) @ axis / (axis @ axis) - cun / total
            if _ == 0 and abs(error) * total <= LIMIT_CUN:
                break
            woman[code] = onto_skin(woman[code] - error * axis)
        else:
            at = start + codes.index(code) * 12 + 6
            out[at : at + 6] = np.round(woman[code] * 10).astype("<i2").tobytes()
            print(code, "moved")
(ASSETS / "body.bin").write_bytes(out)
