# How the body models were made

These scripts are not needed to build the app: their results are in `app/assets`.

```sh
pip install numpy scipy trimesh rtree networkx
git clone --depth 1 https://github.com/Elwyn921/Acu361
git clone --depth 1 https://github.com/makehumancommunity/makehuman
cd tools/body
export ACU361=/path/to/Acu361 MAKEHUMAN=/path/to/makehuman
python export.py   # body.bin and codes.json; copy body.bin to app/assets
python adjust.py   # slides a few points of the woman back to their share
python check.py    # compares both models with the proportions of the standard
python places.py   # points.tsv, from codes.json
```

`fit.py` fits the MakeHuman mesh to the man's skin of Acu361 and poses a woman the same way.
`export.py` carries the points and meridians onto both and writes `body.bin`.
`places.py` holds the descriptions and the rules about current; edit them there, not in the table.

`body.bin`, little endian, lengths in tenths of a millimetre: number of vertices and triangles (u16);
triangles (3 × u16); vertices of the man, then of the woman (3 × i16); distance to the edge of the clothes
for each vertex of the man, then of the woman (i8, −128 and −127 are the eye); 361 points as man, woman
(3 × i16 each); direction of the skin at the points of the man, then of the woman (3 × i8); number of lines
(u16), then for each the meridian and the number of points (u8), and its points on the man and on the woman.

`check.py` measures 148 points: those that the standard places by a number of cun along a limb, the trunk or the head.
The typical error is about 3 mm on both models. Points of the chest and the top of the head differ from the ruler by up to
2.7 cun, because the seven acupuncturists of Acu361 set them by the bones; they are closed for current. The other 213 points
have no such number, so only their descriptions were compared. No specialist has checked the woman's points.

`app/assets/roles.tsv` lists what tradition uses each point for, as keys from `terms.tsv`. It was compiled from common textbook
indications and compared with the open Chinese set [tcm-meridian-3d](https://github.com/Honglouqaz/tcm-meridian-3d)
(CC BY 4.0): of the 161 points for which that set names symptoms, 160 share at least one. The numbers of cun in all
descriptions agree with it too.
