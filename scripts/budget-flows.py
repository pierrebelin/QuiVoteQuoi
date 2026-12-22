"""Extrait les données complémentaires du diagramme des flux, hors serveur.

Usage depuis la racine, avec Python 3.10+ et xlrd :
    python3 scripts/budget-flows.py 2026 > frontend/src/data/budget/2026.json
Les contrôles ont lieu avant l'émission du JSON. Voir data/budget/README.md.
"""

import hashlib
import io
import json
from pathlib import Path
import re
import sys
import unicodedata
from urllib.request import urlopen

import xlrd


# Copie LEGI de l'annexe au Journal officiel, figée pour pouvoir reproduire
# l'extraction. Le lien du texte officiel figure dans le manifeste de l'année.
REVISION = "b0b5d8b7d4d27263019f37ce81775f3c1cd8c640"
ANNEXES = {
    2025: ("LEGIARTI000051173291", "91ee9b7fb6c2432366985096d49437af5a2253a4827dcb59ebf9ccc4ff84df4d"),
    2026: ("LEGIARTI000053511458", "7d6d83720d99b36a84a3e228a4a784646622ca875f609dac558dfef129867b7c"),
}
# Articles d'équilibre 138 et 147. Seuls les soldes sont arrondis au million.
# Les comptes de commerce et d'opérations monétaires sont présentés en solde.
BALANCES = {
    2025: dict(general=-136573, commerce=-564, monetary=96, state=-138996),
    2026: dict(general=-133477, commerce=1, monetary=110, state=-134627),
}
DATA = Path("data/budget")


def check(ok, detail):
    if not ok:
        raise ValueError(detail)


def verified(data, expected):
    check(hashlib.sha256(data).hexdigest() == expected, "Fichier source modifié")
    return data


def annex(manifest):
    year = manifest["year"]
    article, digest = ANNEXES[year]
    url = (f"https://raw.githubusercontent.com/lexifina/france-law/{REVISION}/"
           f"textes/loi/{year}/loi-{manifest['law']['number']}/{article}.md")
    with urlopen(url, timeout=40) as response:
        raw = verified(response.read(), digest)
    return raw.decode("utf-8")


def amount(text):
    return int("".join(text.split())) if text else None


def groups(cells, size):
    check(len(cells) % size == 0, "Table de la loi incomplète")
    for start in range(0, len(cells), size):
        yield cells[start:start + size]


def receipt(code, label, value):
    # Une case vide de l'état A est distincte d'un zéro explicite.
    return dict(code=code, label=label, euros=amount(value))


def group(code, label, value):
    return dict(**receipt(code, label, value), children=[])


def total(rows):
    return sum(row["euros"] or 0 for row in rows)


def reconcile(rows, allowed=None):
    for row in rows:
        if "children" in row:
            reconcile(row["children"])
            delta = row["euros"] - total(row["children"])
            check(delta == (allowed or {}).get(row["code"], 0), (row["label"], delta))


def general_receipts(cells, year):
    """I. Conserver les lignes numérotées, la correction 18 et les fonds à part."""
    summary = next(i for i, cell in enumerate(cells) if cell.startswith("RÉCAPITULATION"))
    headings = []
    for code, label, value in groups(cells[3:summary], 3):
        m = re.match(r"^(\d\d(?: bis| ter| quater)?)\. (.+)", label)
        if not code and m:
            headings.append(group(m[1], m[2], value))
        elif code:
            check(code.isdigit() and len(code) == 4, code)
            headings[-1]["children"].append(receipt(code, label, value))
        elif label.startswith("Remboursements et dégrèvements"):
            check(headings[-1]["code"] == "18" and amount(value) == headings[-1]["euros"], label)
            headings[-1].pop("children")
        else:
            check(bool(re.match(r"^[1234]\. |^Fonds de concours", label)), label)

    # En 2025 deux écarts opposés figurent dans la loi. Garder les montants publiés.
    reconcile(headings, {"14": 1, "17": -1} if year == 2025 else {})
    recap = list(groups(cells[summary + 3:], 3))
    expected = {code: amount(v) for code, _, v in recap if code}
    check(expected == {h["code"]: h["euros"] for h in headings}, "Détail ≠ récapitulation")
    taxes, other, levies = [[h for h in headings if h["code"][0] == k] for k in "123"]
    subtotals = [amount(v) for code, _, v in recap if not code]
    tax_total = subtotals[0]
    check(total(taxes) - tax_total == (1 if year == 2025 else 0), "Total fiscal de l’état A")
    net = tax_total + total(other) - total(levies)
    funds = amount(cells[summary - 1])
    check(subtotals == [tax_total, total(other), tax_total + total(other),
                        total(levies), net, funds], "Totaux de l'état A")
    return dict(taxTotal=tax_total, taxes=taxes, other=other, levies=levies, funds=funds)


def separate_budgets(cells):
    """II. Recettes des budgets annexes, hors fonds de concours."""
    accounts = []
    rows = iter(groups(cells[2:], 2))
    for label, value in rows:
        items = []
        for name, euros in rows:
            if name.startswith("Total des recettes"):
                check(total(items) == amount(euros), label)
                break
            items.append(receipt("", name, euros))
        name, funds = next(rows)
        check(name.startswith("Fonds de concours"), name)
        check(total(items) + amount(funds) == amount(value), label)
        accounts.append(dict(label=label, receipts=items, funds=amount(funds)))
    return accounts


def special_accounts(cells):
    """III et IV. Ne jamais agréger une section avec ses propres lignes."""
    i = cells.index("Total des recettes")
    details = cells[3:i]
    if details[-1] == "" and len(details) % 3 == 1:
        details.pop()
    accounts = []
    for code, label, value in groups(details, 3):
        if code:
            current.append(receipt(code, label, value))
        elif label.startswith("Section"):
            section = group("", label, value)
            accounts[-1]["children"].append(section)
            current = section["children"]
        else:
            accounts.append(group("", label, value))
            current = accounts[-1]["children"]
    reconcile(accounts)
    check(total(accounts) == amount(cells[i + 1]), "Total des comptes spéciaux")
    return [dict(label=a["label"], receipts=a["children"], funds=0) for a in accounts]


def workbook(spec):
    data = verified((DATA / spec["file"]).read_bytes(), spec["sha256"])
    return xlrd.open_workbook(file_contents=data, logfile=io.StringIO()).sheet_by_index(0)


def programmes(manifest):
    """Un croisement action × sous-action × catégorie conserve son CP voté."""
    sheet = workbook(manifest["source"])
    check(" ".join(sheet.cell_value(0, 26).split()) == f"CP (T2 + Hors T2) LFI {manifest['year']}",
          "Colonne des crédits de paiement")
    result, by_line = {}, {}
    for i in range(1, sheet.nrows):
        row = sheet.row_values(i)
        number, category, euros = int(row[3]), int(row[9]), int(row[26])
        check(euros == row[26] and euros >= 0 and category // 10 == int(row[10]), i)
        p = result.setdefault(number, dict(number=number, label=row[4], mission=row[0],
                                           ministry=row[12], account=row[1] if row[2] != "BG" else "BG",
                                           lines=[]))
        check((p["mission"], p["ministry"], p["label"]) == (row[0], row[12], row[4]), number)
        key = number, row[5], row[7]
        if key not in by_line:
            by_line[key] = [row[5], row[6], row[7], row[8], {}]
            p["lines"].append(by_line[key])
        line = by_line[key]
        check(line[1] == row[6] and line[3] == row[8] and category not in line[4], key)
        line[4][category] = euros

    # Les programmes sans dotation figurent dans la nomenclature Chorus.
    names = workbook(manifest["nomenclature"])
    excluded = manifest["nomenclature"].get("absent_from_law", [])
    if manifest["year"] == 2025:
        # Le P834 à zéro subsiste dans Chorus mais manque à l'état D de 2025.
        excluded = [*excluded, 834]
    for number in excluded:
        if number in result:
            check(not credits(result.pop(number)), "Programme exclu doté de crédits")
    for i in range(1, names.nrows):
        row = names.row_values(i)
        if row[3] != "Programme":
            continue
        number = int(row[8])
        if number in excluded or number in result:
            continue
        code, mission = row[11].split(" ", 1)
        result[number] = dict(number=number, label=row[10], mission=mission,
                              ministry=row[6].split(" ", 1)[1],
                              account="BG" if row[4] == "BG" else code[1:], lines=[])
    return sorted(result.values(), key=lambda p: p["number"])


def credits(p):
    return sum(sum(line[4].values()) for line in p["lines"])


def account_name(name):
    return "".join(c for c in unicodedata.normalize("NFD", name.lower()) if c.isalnum())


def overdrafts(text):
    """État E. Plafonds, à ne pas confondre avec des crédits de paiement."""
    parts = text.split("ÉTAT E")[1].split("ÉTAT F")[0].split("II. - COMPTES")
    check(len(parts) == 2, "État E incomplet")
    result = []
    for part in parts:
        cells = [" ".join(s.split()) for s in part.split("|")]
        last = cells.index("Total")
        rows = []
        for code, label, value in groups(cells[3:last], 3):
            if code:
                check(code.isdigit(), code)
                rows.append(receipt(code, label, value))
            else:
                check(label.startswith("Section"), label)
                rows[-1].setdefault("children", []).append(receipt("", label, value))
        reconcile(rows)
        check(total(rows) == amount(cells[last + 1]), "Total des découverts")
        result.append(rows)
    return dict(commerce=result[0], monetary=result[1])


def funding(text, missions, expected):
    """État F. Enveloppes estimées pour le seul budget général."""
    cells = [" ".join(s.split()) for s in text.split("ÉTAT F")[1].split("ÉTAT G")[0].split("|")]
    rows = []
    for i, label in enumerate(cells):
        if not label[1:].startswith("valuation des fonds de concours"):
            continue
        check(cells[i - 8].startswith("Moyens alloués à la mission"), "Structure de l'état F")
        rows.append(receipt("", cells[i - 10], "" if cells[i + 1] == "-" else cells[i + 1]))
        if len(rows) == missions:
            break
    check(len(rows) == len({row["label"] for row in rows}) == missions, "Missions de l'état F")
    check(total(rows) == expected, "Fonds de concours des états A et F")
    return rows


def verify_credits(text, programs, year):
    """États B, C et D. Contrôler chaque mission et programme, pas juste le total."""
    cells = [" ".join(s.split()) for s in text.replace("\u202c", "").split("|")]
    check(cells[-1] == "", "Fin de l'état D")
    rows = []
    personnel = []
    for label, _, value in groups(cells[:-1], 3):
        if value == "Crédits de paiement" or label == "Total":
            continue
        if label.lower().startswith("dont titre 2"):
            personnel.append((account_name(rows[-1][0]), amount(value)))
        else:
            rows.append((label, amount(value)))

    # En 2025, l'état D développe les libellés abrégés du compte et du P832.
    if year == 2025:
        for p in programs:
            if p["number"] == 832:
                p["label"] = next(label for label, _ in rows
                                  if label.startswith("Avances aux collectivités et établissements publics,"))
            if p["account"] == "ZC":
                p["mission"] = next(label for label, _ in rows
                                    if label.startswith("Avances aux collectivités territoriales et "))

    expected = []
    salaries = []
    missions = {}
    for p in programs:
        name = account_name(p["label"])
        expected.append((name, credits(p)))
        mission = account_name(p["mission"])
        missions[mission] = missions.get(mission, 0) + credits(p)
        title2 = sum(v for line in p["lines"] for k, v in line[4].items() if k // 10 == 2)
        if title2:
            salaries.append((name, title2))
    expected.extend(missions.items())
    check(sorted(expected) == sorted((account_name(l), v) for l, v in rows), "Missions et programmes")
    check(sorted(salaries) == sorted(personnel), "Crédits du titre 2")


def extract(manifest, text):
    year = manifest["year"]
    cells = [" ".join(s.split()) for s in text.split("ÉTAT B")[0].split("|")]
    cuts = [next(i for i, c in enumerate(cells) if c.startswith(n)) for n in ("II.", "III.", "IV.")]
    bg = general_receipts(cells[:cuts[0]], year)
    tables = {
        "BA": separate_budgets(cells[cuts[0]:cuts[1]]),
        "CAS": special_accounts(cells[cuts[1]:cuts[2]]),
        "CCF": special_accounts(cells[cuts[2]:]),
    }
    programs = programmes(manifest)
    general = [p for p in programs if p["account"] == "BG"]
    expected = manifest["expected"]
    check(len(general) == expected["programmes"], "Nombre de programmes BG")
    check(len({p["mission"] for p in general}) == expected["missions"], "Nombre de missions BG")
    check(sum(map(credits, general)) == expected["general_budget_cp_euros"], "Total brut BG")
    accounts = []
    other = {p["account"]: account_name(p["mission"]) for p in programs if p["account"] != "BG"}
    for kind, entries in tables.items():
        for entry in entries:
            # La loi développe le libellé Chorus des avances aux collectivités en 2025.
            codes = [k for k, name in other.items() if account_name(entry["label"]).startswith(name)]
            check(len(codes) == 1, entry["label"])
            entry["code"] = codes[0]
            accounts.append(dict(kind=kind, **entry))
    check(len(accounts) == len(other) == len({a["code"] for a in accounts}), "Couverture des comptes")
    # Vérification indépendante des colonnes CP des états B, C et D.
    bcd = text.split("ÉTAT B")[1].split("ÉTAT E")[0]
    verify_credits(bcd, programs, year)
    totals = re.findall(r"\bTotal\s*\|\s*[\d\s]+\|\s*([\d\s]+)\|", bcd, re.I)
    actual = [sum(map(credits, general))]
    for entries in tables.values():
        actual.append(sum(credits(p) for p in programs if p["account"] in [a["code"] for a in entries]))
    check(actual == [amount(v) for v in totals], (actual, totals))
    net = sum(credits(p) for p in general if p["number"] != 200)
    balance = bg["taxTotal"] + total(bg["other"]) - total(bg["levies"]) - net
    check(round(balance / 1e6) == BALANCES[year]["general"], balance)
    return dict(year=year, law=manifest["law"]["number"], balances=BALANCES[year],
                **bg, accounts=accounts, programmes=programs, overdrafts=overdrafts(text),
                funding=funding(text, expected["missions"], bg["funds"]))


def render(result):
    # Rester lisible dans Git, une ligne par programme ou rubrique.
    def encode(item):
        return json.dumps(item, ensure_ascii=False, separators=(",", ":"))
    def value(item):
        if isinstance(item, list):
            return "[\n    " + ",\n    ".join(map(encode, item)) + "\n  ]"
        return encode(item)
    return "{\n  " + ",\n  ".join(f'"{k}": {value(v)}' for k, v in result.items()) + "\n}"


if __name__ == "__main__":
    spec = json.loads((DATA / f"lfi-{int(sys.argv[1])}.json").read_text(encoding="utf-8"))
    print(render(extract(spec, annex(spec))))
