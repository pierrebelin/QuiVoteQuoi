#!/usr/bin/env python3
"""Portraits des députés et des membres du Gouvernement, depuis Wikimedia Commons.

Lit `scripts/actor-portraits.json`, le choix relu à la main :

    "PA1234": {"name": "Prénom Nom", "file": "Fichier Commons.jpg", "crop": [x, y, côté]}

`crop` est un carré, en fractions de la largeur de l'image (x, y : coin haut
gauche). Écrit `frontend/public/portraits/<uid>.webp` (240 px, sans métadonnées)
et, dans `frontend/src/content/`, `actorPortraitIds.json` et
`actorPortraitCredits.json`.

    pip install pillow
    python3 scripts/build-actor-portraits.py            # images manquantes et crédits
    python3 scripts/build-actor-portraits.py --all      # refait toutes les images

Ajouter une personne : le fichier vient de la fiche Wikidata dont « Sycomore /
identifiant Assemblée nationale » (P4123) est le numéro de l'uid, jamais d'un
nom seul (homonymes). Changer une photo : supprimer aussi son `.webp`.

Wikimedia sert les vignettes aux tailles standard et refuse (429) les
originaux demandés en série : ne pas changer SIZES sans lire https://w.wiki/GHai.
"""
import argparse
import html
import io
import json
import re
import time
import unicodedata
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

from PIL import Image, ImageOps

ROOT = Path(__file__).resolve().parent.parent
SELECTION = ROOT / 'scripts/actor-portraits.json'
IMAGES = ROOT / 'frontend/public/portraits'
CONTENT = ROOT / 'frontend/src/content'
SIZES = (250, 330, 500, 960, 1280, 1920)
OUTPUT = 240
USER_AGENT = 'actor-portraits/1.0'


def get(url):
    for _ in range(5):
        try:
            request = urllib.request.Request(url, headers={'User-Agent': USER_AGENT})
            return urllib.request.urlopen(request, timeout=40).read()
        except urllib.error.HTTPError as error:
            if error.code != 429:
                raise
            time.sleep(int(error.headers.get('Retry-After') or 10))
    raise RuntimeError(f'Trop de requêtes : {url}')


def text(value):
    return re.sub(r'\s+', ' ', html.unescape(re.sub(r'<[^>]*>', ' ', str(value)))).strip()


def author(meta):
    name = re.sub(r'\s*\((If you can improve|IFREMER).*', '', meta('Artist')).strip()
    notice = meta('Attribution')
    if '©' in notice and 'European Union' in notice:
        return notice
    return name or notice or 'Auteur non précisé'


def describe(files):
    """Métadonnées Commons par nom de fichier, par lots de 50."""
    found = {}
    for start in range(0, len(files), 50):
        query = urllib.parse.urlencode({
            'action': 'query', 'format': 'json', 'formatversion': '2', 'prop': 'imageinfo',
            'iiprop': 'url|size|extmetadata', 'iiurlwidth': '250',
            'titles': '|'.join(f'File:{name}' for name in files[start:start + 50]),
        })
        for page in json.loads(get(f'https://commons.wikimedia.org/w/api.php?{query}'))['query']['pages']:
            if 'imageinfo' not in page:
                continue
            info = page['imageinfo'][0]
            extra = info.get('extmetadata', {})

            def meta(key, extra=extra):
                return text(extra.get(key, {}).get('value', ''))

            year = re.search(r'(?:19|20)\d\d', meta('DateTimeOriginal'))
            found[page['title'].removeprefix('File:')] = {
                'width': info['width'], 'thumb': info['thumburl'].split('?')[0], 'page': info['descriptionurl'],
                'author': author(meta), 'license': meta('LicenseShortName'),
                'license_url': meta('LicenseUrl') or None, 'year': year and year[0],
            }
        time.sleep(1)
    return found


def fetch(info, side):
    """Plus petite vignette standard où le carré fait au moins OUTPUT pixels."""
    available = [size for size in SIZES if size < info['width']]
    size = next((s for s in available if s * side >= OUTPUT), available[-1] if available else None)
    # « lossy-page1- » : préfixe des vignettes tirées d'un TIFF.
    url = re.sub(r'/(lossy-page1-)?\d+px-', rf'/\g<1>{size}px-', info['thumb']) if size else info['thumb']
    image = ImageOps.exif_transpose(Image.open(io.BytesIO(get(url))))
    if image.mode != 'RGB':
        image = image.convert('RGBA')
        white = Image.new('RGBA', image.size, 'white')
        white.alpha_composite(image)
        image = white.convert('RGB')
    return image


def write_portrait(image, crop, path):
    x, y, side = (round(value * image.width) for value in crop)
    side = min(side, image.width - x, image.height - y)
    square = image.crop((x, y, x + side, y + side)).resize((OUTPUT, OUTPUT), Image.LANCZOS)
    square.save(path, 'WEBP', quality=78, method=6)


def sort_key(name):
    first, _, last = name.partition(' ')
    plain = unicodedata.normalize('NFD', f'{last} {first}').encode('ascii', 'ignore').decode()
    return plain.lower()


def dump(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=1) + '\n', encoding='utf-8')


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--all', action='store_true', help='refaire aussi les images déjà présentes')
    options = parser.parse_args()

    selection = json.loads(SELECTION.read_text(encoding='utf-8'))
    infos = describe(sorted({entry['file'] for entry in selection.values()}))
    missing = [f"{uid} {entry['file']}" for uid, entry in selection.items() if entry['file'] not in infos]
    if missing:
        raise SystemExit('Fichiers absents de Commons :\n' + '\n'.join(missing))

    IMAGES.mkdir(parents=True, exist_ok=True)
    for stale in IMAGES.glob('*.webp'):
        if stale.stem not in selection:
            stale.unlink()
    for uid, entry in selection.items():
        path = IMAGES / f'{uid}.webp'
        if options.all or not path.exists():
            write_portrait(fetch(infos[entry['file']], entry['crop'][2]), entry['crop'], path)
            print(path.name)

    credits = {}
    for uid, entry in sorted(selection.items(), key=lambda item: sort_key(item[1]['name'])):
        info = infos[entry['file']]
        credits[uid] = {'name': entry['name'], 'file': entry['file'],
                        **{key: info[key] for key in ('page', 'author', 'license', 'license_url', 'year')}}
    dump(CONTENT / 'actorPortraitCredits.json', credits)
    dump(CONTENT / 'actorPortraitIds.json', sorted(credits))
    print(f'{len(credits)} portraits')


if __name__ == '__main__':
    main()
