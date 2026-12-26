#!/usr/bin/env python3
"""Bewaart de downloadstand van de plugin en tekent er een grafiek van.

GitHub geeft alleen de totaalstand per bestand, geen verloop. De workflow
`downloads.yml` draait dit daarom elke dag op de tak `statistieken`.
Alleen .so, .dll en .dylib tellen: plugin.toml wordt ook zonder installatie
opgehaald en de bibliotheek is een aparte download.

Gebruik: downloads_meten.py MAP            meten en tekenen
         downloads_meten.py MAP --teken    alleen tekenen
"""

import csv
import datetime as dt
import json
import os
import sys
import urllib.request

API = "https://api.github.com/repos/groetg/Open-NLCS-Studio/releases?per_page=100&page={}"
PLATFORMS = {".so": "Linux", ".dll": "Windows", ".dylib": "macOS"}
KOP = ["datum", "versie", "platform", "downloads"]
MAANDEN = "jan feb mrt apr mei jun jul aug sep okt nov dec".split()


def haal_stand():
    rijen, pagina = [], 1
    while True:
        verzoek = urllib.request.Request(API.format(pagina))
        verzoek.add_header("Accept", "application/vnd.github+json")
        if token := os.environ.get("GITHUB_TOKEN"):
            verzoek.add_header("Authorization", f"Bearer {token}")
        with urllib.request.urlopen(verzoek, timeout=30) as antwoord:
            releases = json.load(antwoord)
        for release in releases:
            for bestand in release["assets"]:
                platform = PLATFORMS.get(os.path.splitext(bestand["name"])[1])
                if platform:
                    rijen.append((release["tag_name"], platform, bestand["download_count"]))
        if len(releases) < 100:
            return sorted(rijen)
        pagina += 1


def lees(pad):
    if not os.path.exists(pad):
        return []
    with open(pad, newline="", encoding="utf-8") as f:
        return [(r["datum"], r["versie"], r["platform"], int(r["downloads"])) for r in csv.DictReader(f)]


def totalen(rijen):
    """Totaal per dag. Per bestand telt de hoogste stand tot dan toe, zodat een
    verwijderde of opnieuw geplaatste release het totaal niet laat dalen."""
    hoogste, uit = {}, {}
    for datum, versie, platform, aantal in sorted(rijen):
        sleutel = (versie, platform)
        hoogste[sleutel] = max(hoogste.get(sleutel, 0), aantal)
        uit[dt.date.fromisoformat(datum)] = sum(hoogste.values())
    return uit


def per_week(totaal):
    """Nieuwe downloads per volledig gemeten week (maandag t/m zondag)."""
    dagen = sorted(totaal)

    def stand(dag):
        eerder = [d for d in dagen if d <= dag]
        return totaal[eerder[-1]] if eerder else None

    weken = []
    maandag = dagen[0] - dt.timedelta(days=dagen[0].weekday())
    while maandag + dt.timedelta(days=6) <= dagen[-1]:
        begin = stand(maandag - dt.timedelta(days=1))
        if begin is not None:
            weken.append((maandag, stand(maandag + dt.timedelta(days=6)) - begin))
        maandag += dt.timedelta(days=7)
    return weken


def datum_nl(dag, jaar=False):
    return f"{dag.day} {MAANDEN[dag.month - 1]}" + (f" {dag.year}" if jaar else "")


def nette_stap(hoogste):
    macht = 1
    while True:
        for f in (1, 2, 5):
            if hoogste <= 4 * f * macht:
                return f * macht
        macht *= 10


def teken(totaal):
    dagen = sorted(totaal)
    eerste, laatste = dagen[0], dagen[-1]
    weken = per_week(totaal)[-26:]
    B, L, R = 760, 56, 60
    hoog = 520 if len(weken) >= 2 else 300
    uit = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {B} {hoog}" width="{B}" height="{hoog}" role="img" '
        f'aria-label="Downloads van Open NLCS Studio: {totaal[laatste]} op {datum_nl(laatste, True)}">',
        "<style>text{font:13px system-ui,-apple-system,'Segoe UI',sans-serif;fill:#52514e}"
        ".v{fill:#fcfcfb}.k{font-size:16px;font-weight:600;fill:#0b0b0b}.w{font-weight:600;fill:#0b0b0b}"
        ".r{stroke:#e1e0d9}.l{fill:none;stroke:#2a78d6;stroke-width:2;stroke-linejoin:round}"
        ".p{fill:#2a78d6;stroke:#fcfcfb;stroke-width:2}.s{fill:#2a78d6}"
        "@media(prefers-color-scheme:dark){text{fill:#c3c2b7}.v{fill:#1a1a19}.k,.w{fill:#fff}.r{stroke:#383835}"
        ".l{stroke:#3987e5}.p{fill:#3987e5;stroke:#1a1a19}.s{fill:#3987e5}}</style>",
        f'<rect class="v" width="{B}" height="{hoog}" rx="8"/>',
    ]

    def vak(boven, onder, hoogste):
        stap = nette_stap(max(hoogste, 1))
        top = stap * max(1, -(-hoogste // stap))
        y = lambda n: onder - (onder - boven) * n / top
        for n in range(0, top + 1, stap):
            uit.append(f'<line class="r" x1="{L}" x2="{B - R}" y1="{y(n):.1f}" y2="{y(n):.1f}"/>')
            uit.append(f'<text x="{L - 10}" y="{y(n) + 4:.1f}" text-anchor="end">{n}</text>')
        return y

    uit.append(f'<text class="k" x="20" y="30">Totaal aantal downloads van de plugin</text>')
    uit.append(f'<text x="20" y="50">Windows, Linux en macOS samen, gemeten t/m {datum_nl(laatste, True)}</text>')
    y = vak(80, 250, totaal[laatste])
    duur = (laatste - eerste).days
    x = lambda d: L + (B - R - L) * (d - eerste).days / duur if duur else L
    if duur:
        punten = " ".join(f"{x(d):.1f},{y(totaal[d]):.1f}" for d in dagen)
        uit.append(f'<polyline class="l" points="{punten}"/>')
        uit.append(f'<text x="{B - R}" y="274" text-anchor="middle">{datum_nl(laatste)}</text>')
    else:
        uit.append(f'<text x="{(L + B - R) / 2}" y="274" text-anchor="middle">De meting is net gestart; elke dag komt er een punt bij.</text>')
    uit.append(f'<text x="{L}" y="274" text-anchor="{"middle" if duur else "start"}">{datum_nl(eerste)}</text>')
    px, py = x(laatste), y(totaal[laatste])
    uit.append(f'<circle class="p" cx="{px:.1f}" cy="{py:.1f}" r="5"/>')
    uit.append(f'<text class="w" x="{px + 11:.1f}" y="{py + 4:.1f}">{totaal[laatste]}</text>')

    if len(weken) >= 2:
        uit.append('<text class="k" x="20" y="320">Nieuwe downloads per week</text>')
        hoogste = max(n for _, n in weken)
        y = vak(350, 470, hoogste)
        vakbreedte = (B - R - L) / len(weken)
        breed = min(24, vakbreedte - 2)
        for i, (maandag, n) in enumerate(weken):
            mx = L + vakbreedte * (i + 0.5)
            if n:
                h, r = 470 - y(n), min(4, breed / 2, 470 - y(n))
                uit.append(
                    f'<path class="s" d="M{mx - breed / 2:.1f} 470v{-(h - r):.1f}q0 {-r:.1f} {r:.1f} {-r:.1f}'
                    f'h{breed - 2 * r:.1f}q{r:.1f} 0 {r:.1f} {r:.1f}v{h - r:.1f}z"/>'
                )
            if i == len(weken) - 1:
                uit.append(f'<text class="w" x="{mx:.1f}" y="{y(n) - 7:.1f}" text-anchor="middle">{n}</text>')
            if (len(weken) - 1 - i) % -(-len(weken) // 8) == 0:
                uit.append(f'<text x="{mx:.1f}" y="492" text-anchor="middle">{datum_nl(maandag)}</text>')
        uit.append(f'<text x="{L}" y="511">Week vanaf maandag</text>')
    return "\n".join(uit + ["</svg>", ""])


def main():
    map_ = sys.argv[1]
    pad = os.path.join(map_, "downloads.csv")
    rijen = lees(pad)
    if "--teken" not in sys.argv:
        vandaag = dt.datetime.now(dt.timezone.utc).date().isoformat()
        rijen = [r for r in rijen if r[0] != vandaag] + [(vandaag, *r) for r in haal_stand()]
        with open(pad, "w", newline="", encoding="utf-8") as f:
            schrijver = csv.writer(f, lineterminator="\n")
            schrijver.writerow(KOP)
            schrijver.writerows(rijen)
    totaal = totalen(rijen)
    with open(os.path.join(map_, "downloads.svg"), "w", encoding="utf-8") as f:
        f.write(teken(totaal))
    print(f"{max(totaal)}: {totaal[max(totaal)]} downloads")


if __name__ == "__main__":
    main()
