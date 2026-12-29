"""Maakt crates/nlcs_ocs_plugin/assets/vliegdata.bin: per vak van 500 meter de
dagen waarop de luchtfoto's van dat jaar zijn gemaakt.

Bron: Beeldmateriaal Nederland, CC BY 4.0 (https://www.beeldmateriaal.nl/dataroom).
Zet deze bestanden in een map en geef die map mee:
  LR_BMO_2016.zip ... LR_BMO_2020.zip   (25 cm, "Beeldmiddenoverzicht" LRL)
  BMO2021.zip ... BMO2024.zip           (8 cm, "Beeldmiddenoverzicht" HRL)
  2025_beeldmiddenoverzicht.gpkg
  voortgang_2026.json                   (WFS van de voortgangskaart, per blok
                                         alleen de laatste vliegdag)
Nodig: numpy, scipy, shapely, pyproj.  Gebruik: vliegdata.py <map> <uitvoer>

Een vak krijgt de dag van de dichtstbijzijnde opname. Ligt een opname van een
andere dag bijna even dichtbij, dan staan beide dagen erin: waar de naad in de
samengestelde foto loopt, staat niet in deze bestanden.
"""

import datetime
import json
import re
import sqlite3
import struct
import sys
import zipfile

import numpy as np
from pyproj import Transformer
from scipy.spatial import cKDTree
from shapely import contains_xy
from shapely.geometry import shape
from shapely.ops import transform

MAP, UIT = sys.argv[1:3]
CEL, X0, Y0 = 500, 0, 300_000
NX, NY = 300_000 // CEL, 330_000 // CEL
gx, gy = np.meshgrid(X0 + CEL * (np.arange(NX) + 0.5), Y0 + CEL * (np.arange(NY) + 0.5))
VAKKEN = np.c_[gx.ravel(), gy.ravel()]


def uit_zip(naam, veld):
    """De plek en de dag (jjjjmmdd) van elke opname uit een shapefile."""
    z = zipfile.ZipFile(f"{MAP}/{naam}")
    dbf = [n for n in z.namelist() if re.search(r"middenoverzicht(_\w+)?\.dbf$", n)][0]
    b = z.read(dbf)
    aantal, kop, rij = struct.unpack("<IHH", b[4:12])
    p, begin = 32, 1
    while b[p] != 13:
        breed = b[p + 16]
        if b[p : p + 11].split(b"\0")[0].decode("latin1").lower() == veld:
            van, tot = begin, begin + breed
        begin += breed
        p += 32
    dagen = []
    for i in range(aantal):
        dag = b[kop + i * rij + van : kop + i * rij + tot].decode("latin1").strip()
        dagen.append("20" + dag if len(dag) == 6 else dag)
    b, p, plekken = z.read(dbf[:-3] + "shp"), 100, []
    while p < len(b):
        plekken.append(struct.unpack("<2d", b[p + 12 : p + 28]))
        p += 8 + struct.unpack(">i", b[p + 4 : p + 8])[0] * 2
    return np.array(plekken), np.array(dagen)


def dagnummer(dag):
    return datetime.date(int(dag[:4]), int(dag[4:6]), int(dag[6:])).timetuple().tm_yday


def getal(n):
    uit = bytearray()
    while n > 127:
        uit.append(n & 127 | 128)
        n >>= 7
    uit.append(n)
    return uit


def jaarblok(jaar, uiterlijk, reeksen, vak):
    uit = bytearray(struct.pack("<HB", jaar, uiterlijk)) + getal(len(reeksen))
    for dagen in reeksen:
        uit += getal(len(dagen))
        for dag in dagen:
            uit += struct.pack("<H", dag)
    grens = np.r_[0, np.flatnonzero(np.diff(vak)) + 1, len(vak)]
    for van, tot in zip(grens[:-1], grens[1:]):
        uit += getal(int(vak[van])) + getal(int(tot - van))
    print(jaar, len(reeksen), "reeksen,", len(uit), "bytes")
    return uit


def van_opnames(jaar, plekken, dagen):
    datums = sorted(set(dagen))
    afstand = np.stack([cKDTree(plekken[dagen == d]).query(VAKKEN)[0] for d in datums])
    kleinste = afstand.min(0)
    scherp = jaar >= 2021
    erbij = afstand <= kleinste * 1.25 + (100 if scherp else 300)
    leeg = kleinste > (1500 if scherp else 4000)
    # Een opname van een ander jaar (in 2017 zitten er van 2016): dan geen dag.
    for i, d in enumerate(datums):
        if d[:4] != str(jaar):
            leeg |= erbij[i]
    nummers, reeksen, vak = {}, [], np.zeros(len(VAKKEN), int)
    for i in np.flatnonzero(~leeg):
        sleutel = tuple(np.flatnonzero(erbij[:, i]))
        if sleutel not in nummers:
            reeksen.append([dagnummer(datums[j]) for j in sleutel])
            nummers[sleutel] = len(reeksen)
        vak[i] = nummers[sleutel]
    return jaarblok(jaar, 0, reeksen, vak)


blokken = []
for jaar in range(2016, 2025):
    naam = f"LR_BMO_{jaar}.zip" if jaar < 2021 else f"BMO{jaar}.zip"
    blokken.append(van_opnames(jaar, *uit_zip(naam, "date" if jaar == 2016 else "fotodatum")))
rijen = (
    sqlite3.connect(f"{MAP}/2025_beeldmiddenoverzicht.gpkg")
    .execute('select x, y, opnamedatum from "2025_beeldmiddenoverzicht"')
    .fetchall()
)
blokken.append(
    van_opnames(
        2025,
        np.array([r[:2] for r in rijen]),
        np.array([r[2].replace("-", "") for r in rijen]),
    )
)
naar_rd = Transformer.from_crs(4326, 28992, always_xy=True).transform
delen = json.load(open(f"{MAP}/voortgang_2026.json"))["features"]
dagen = sorted({d["properties"]["laatste_vlucht"] for d in delen})
vak = np.zeros(len(VAKKEN), int)
for deel in delen:
    vlak = transform(naar_rd, shape(deel["geometry"])).buffer(0)
    vak[contains_xy(vlak, *VAKKEN.T)] = dagen.index(deel["properties"]["laatste_vlucht"]) + 1
blokken.append(jaarblok(2026, 1, [[dagnummer(d.replace("-", ""))] for d in dagen], vak))

with open(UIT, "wb") as f:
    f.write(struct.pack("<HHHB", CEL, NX, NY, len(blokken)) + b"".join(blokken))
