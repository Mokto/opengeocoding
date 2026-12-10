import importlib.util
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("places", Path(__file__).with_name("sample-places.py"))
places = importlib.util.module_from_spec(spec)
spec.loader.exec_module(places)

V = "http://www.wikidata.org/entity/"


def row(qid, code, label, parent, point="Point(23.65 44.8)"):
    return {"item": {"value": V + qid}, "code": {"value": code}, "label": {"value": label},
            "parent": {"value": V + parent}, "point": {"value": point}}


def unit(code, name, tip, sup, jud="18", niv="3"):
    return {"SIRUTA": code, "DENLOC": name, "TIP": tip, "SIRSUP": sup, "JUD": jud, "NIV": niv}


SQUARE = [[(23.5, 44.7), (23.8, 44.7), (23.8, 44.9), (23.5, 44.9), (23.5, 44.7)]]
REGISTER = {
    "181": unit("181", "JUDEŢUL GORJ", "40", "1", niv="1"),
    "80506": unit("80506", "HUREZANI", "3", "181", niv="2"),
    "80515": unit("80515", "HUREZANI", "22", "80506"),
    "80551": unit("80551", "TOTEA DE HUREZANI", "23", "80506"),
    "80560": unit("80560", "PLOPU", "23", "80506"),
    "80579": unit("80579", "BUSUIOCI", "23", "80506"),
    "90001": unit("90001", "ORAŞ TISMANA", "2", "181", niv="2"),
}
ITEMS = [
    row("Q1", "181", "Gorj", "Q0"),
    row("Q2", "80506", "Hurezani", "Q1"),
    row("Q3", "80551", "Totea de Hurezani", "Q2"),
    row("Q4", "80560", "Plopul", "Q2"),
    row("Q5", "80579", "Busuioci", "Q2", point="Point(25.0 46.0)"),
    row("Q6", "90001", "Tismana", "Q1"),
]


class Places(unittest.TestCase):
    def test_vetted_against_siruta_and_ancpi(self):
        items = places.read_items(ITEMS)
        bounds = {"80506": (SQUARE, 60.0), "90001": (SQUARE, 3000.0)}
        eligible, rejected = places.vet(items, REGISTER, bounds)
        self.assertEqual(
            sorted((e["qid"], e["cohort"], e["unit"], e["county"], e["radius_km"]) for e in eligible),
            [("Q2", "commune", "Hurezani", "Gorj", 8.7), ("Q3", "village", "Hurezani", "Gorj", 3.0),
             ("Q6", "town", "Tismana", "Gorj", 15.0)],
        )
        self.assertEqual(rejected["name_differs"], 1)
        self.assertEqual(rejected["outside_boundary"], 1)

    def test_written_as_addresses_write_them(self):
        village = {"cohort": "village", "tip": "23", "name": "Totea de Hurezani", "unit": "Hurezani", "county": "Gorj"}
        self.assertEqual(places.queries(village, True), [
            ("labelled", "Sat Totea de Hurezani, Comuna Hurezani, Județul Gorj"),
            ("short", "sat Totea de Hurezani, com. Hurezani, jud. Gorj"),
            ("ascii", "sat Totea de Hurezani, com. Hurezani, judetul Gorj"),
            ("english", "Totea de Hurezani, Gorj County, Romania"),
        ])
        commune = {"cohort": "commune", "tip": "3", "name": "Bălești", "county": "Argeș"}
        self.assertEqual(places.queries(commune, False), [
            ("labelled", "Comuna Bălești, județul Argeș"),
            ("short", "com. Băleşti, jud. Argeş"),
            ("ascii", "Comuna Balesti, judetul Arges"),
        ])
        town = {"cohort": "town", "tip": "4", "name": "Dej", "county": "Cluj"}
        self.assertEqual(places.queries(town, True)[1], ("short", "mun. Dej, jud. Cluj"))

    def test_english_only_for_the_county_s_one_name(self):
        names = places.names_by_county(REGISTER)
        commune = {"cohort": "commune", "code": "80506", "jud": "18", "name": "Hurezani"}
        village = {"cohort": "village", "code": "80515", "jud": "18", "name": "Hurezani"}
        self.assertTrue(places.unique_in_county(commune, REGISTER, names))
        self.assertFalse(places.unique_in_county(village, REGISTER, names))

    def test_inside_counts_holes(self):
        holed = SQUARE + [[(23.6, 44.75), (23.7, 44.75), (23.7, 44.85), (23.6, 44.85), (23.6, 44.75)]]
        self.assertTrue(places.inside(holed, 23.55, 44.8))
        self.assertFalse(places.inside(holed, 23.65, 44.8))


if __name__ == "__main__":
    unittest.main()
