# How the body models were made

These scripts are not needed to build the app: their results are in `app/assets`.

```sh
pip install numpy scipy trimesh rtree networkx
git clone --depth 1 https://github.com/Elwyn921/Acu361
git clone --depth 1 https://github.com/makehumancommunity/makehuman
cd tools/body
export ACU361=/path/to/Acu361 MAKEHUMAN=/path/to/makehuman
python export.py   # body.bin and codes.json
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
