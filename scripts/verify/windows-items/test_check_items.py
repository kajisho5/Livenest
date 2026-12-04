#!/usr/bin/env python3
"""check_items.py が、決まりを破った定義を落とすことを確かめる（標準ライブラリだけ）。"""
import copy
import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import check_items  # noqa: E402

GOOD = {
    "id": "win.sample.example-setting",
    "os": {"family": "windows", "min_build": 22000, "max_build": None},
    "title": {"en": "Example", "ja": "見本"},
    "why": {"en": "Why", "ja": "理由"},
    "source": [{"url": "https://example.com/doc", "checked": "2026-12-04", "official": True,
                "says": {"en": "It says so", "ja": "そう書いてある"}}],
    "read": {"kind": "registry"},
    "want": {"value": 0, "profiles": {}},
    "apply": {"kind": "registry"},
    "revert": {"kind": "restore-previous"},
    "needs": {"admin": {"read": False, "apply": True}, "restart": "none"},
    "risk": {"en": "Risk", "ja": "副作用"},
}
NAME = "win.sample.example-setting.json"


class CheckItems(unittest.TestCase):
    def errors(self, change):
        item = copy.deepcopy(GOOD)
        change(item)
        return check_items.check_item(item, NAME)

    def test_good_item_passes(self):
        self.assertEqual(check_items.check_item(copy.deepcopy(GOOD), NAME), [])

    def test_source_is_required(self):
        self.assertTrue(self.errors(lambda i: i.pop("source")))
        self.assertTrue(self.errors(lambda i: i.update(source=[])))

    def test_source_needs_url_and_date(self):
        self.assertTrue(self.errors(lambda i: i["source"][0].pop("url")))
        self.assertTrue(self.errors(lambda i: i["source"][0].update(url="http://example.com")))
        self.assertTrue(self.errors(lambda i: i["source"][0].pop("checked")))
        self.assertTrue(self.errors(lambda i: i["source"][0].update(checked="yesterday")))

    def test_source_needs_an_official_page(self):
        self.assertTrue(self.errors(lambda i: i["source"][0].update(official=False)))

    def test_apply_needs_revert(self):
        self.assertTrue(self.errors(lambda i: i.update(revert=None)))

    def test_manual_item(self):
        def manual(i):
            i["apply"] = {"kind": "manual", "steps": {"en": "Do it", "ja": "手で行う"}}
            i["revert"] = None
        self.assertEqual(self.errors(manual), [])

        def manual_without_steps(i):
            i["apply"] = {"kind": "manual"}
            i["revert"] = None
        self.assertTrue(self.errors(manual_without_steps))

    def test_both_languages(self):
        self.assertTrue(self.errors(lambda i: i["title"].pop("ja")))
        self.assertTrue(self.errors(lambda i: i["risk"].update(en="")))
        self.assertTrue(self.errors(lambda i: i["read"].update(note={"en": "only English"})))

    def test_banned_character(self):
        self.assertTrue(self.errors(lambda i: i["why"].update(ja="新しい\u7248")))

    def test_file_name_matches_id(self):
        item = copy.deepcopy(GOOD)
        self.assertTrue(check_items.check_item(item, "other.json"))

    def test_each(self):
        def good(i):
            i["each"] = {"kind": "display", "filter": {}, "key": "device-name", "label": "device-name"}
        self.assertEqual(self.errors(good), [])
        self.assertTrue(self.errors(lambda i: i.update(each={"kind": "display", "filter": {}, "key": "device-name"})))
        self.assertTrue(self.errors(lambda i: i.update(each={"kind": "printer", "filter": {}, "key": "k", "label": "l"})))
        self.assertTrue(self.errors(lambda i: i.update(each={"kind": "display", "key": "k", "label": "l"})))
        self.assertTrue(self.errors(lambda i: i.update(each="display")))

    @staticmethod
    def steps_only(i):
        i["title"] = {"en": "Example (Livenest cannot check this)", "ja": "見本（Livenest では確かめられない）"}
        i["read"] = {"kind": "none", "cannot_check": {"en": "No documented way to read it", "ja": "読む公式の方法がない"}}
        i["apply"] = {"kind": "manual", "steps": {"en": "Do it", "ja": "手で行う"}}
        i["revert"] = None

    def test_steps_only_item(self):
        self.assertEqual(self.errors(self.steps_only), [])

    def test_steps_only_item_must_say_it_cannot_be_checked(self):
        def no_reason(i):
            self.steps_only(i)
            i["read"].pop("cannot_check")
        self.assertTrue(self.errors(no_reason))

        def plain_title(i):
            self.steps_only(i)
            i["title"] = {"en": "Example", "ja": "見本"}
        self.assertTrue(self.errors(plain_title))

    def test_steps_only_item_cannot_change_anything(self):
        def automatic(i):
            self.steps_only(i)
            i["apply"] = {"kind": "registry"}
            i["revert"] = {"kind": "restore-previous"}
        self.assertTrue(self.errors(automatic))

        def per_device(i):
            self.steps_only(i)
            i["each"] = {"kind": "display", "filter": {}, "key": "k", "label": "l"}
        self.assertTrue(self.errors(per_device))

    def test_os_range_is_required(self):
        self.assertTrue(self.errors(lambda i: i["os"].pop("min_build")))
        self.assertTrue(self.errors(lambda i: i["os"].pop("max_build")))
        self.assertTrue(self.errors(lambda i: i["os"].update(min_build=True)))

    def test_id_must_match_the_os_family(self):
        self.assertTrue(self.errors(lambda i: i["os"].update(family="macos", min_version="15", max_version="26")))
        self.assertTrue(self.errors(lambda i: i["os"].update(family="linux")))


MAC_GOOD = copy.deepcopy(GOOD)
MAC_GOOD.update(
    id="mac.sample.example-setting",
    os={"family": "macos", "min_version": "15", "max_version": "26"},
    read={"kind": "pmset-custom"},
    apply={"kind": "manual", "steps": {"en": "Do it", "ja": "手で行う"}},
    revert=None,
)
MAC_NAME = "mac.sample.example-setting.json"


class CheckMacItems(unittest.TestCase):
    def errors(self, change):
        item = copy.deepcopy(MAC_GOOD)
        change(item)
        return check_items.check_item(item, MAC_NAME)

    def test_good_item_passes(self):
        self.assertEqual(check_items.check_item(copy.deepcopy(MAC_GOOD), MAC_NAME), [])

    def test_version_range_is_required(self):
        self.assertTrue(self.errors(lambda i: i["os"].pop("min_version")))
        self.assertTrue(self.errors(lambda i: i["os"].pop("max_version")))

    def test_windows_build_numbers_are_not_a_macos_range(self):
        self.assertTrue(self.errors(lambda i: i.update(os={"family": "macos", "min_build": 22000, "max_build": None})))

    def test_version_must_look_like_a_version(self):
        self.assertTrue(self.errors(lambda i: i["os"].update(min_version=15)))
        self.assertTrue(self.errors(lambda i: i["os"].update(min_version="Sequoia")))
        self.assertTrue(self.errors(lambda i: i["os"].update(min_version="15.")))
        self.assertTrue(self.errors(lambda i: i["os"].update(max_version="26.x")))
        self.assertTrue(self.errors(lambda i: i["os"].update(max_version=26)))

    def test_accepted_ranges(self):
        self.assertEqual(self.errors(lambda i: i["os"].update(max_version=None)), [])
        self.assertEqual(self.errors(lambda i: i["os"].update(min_version="15", max_version="15")), [])
        self.assertEqual(self.errors(lambda i: i["os"].update(min_version="15.6", max_version="15")), [])
        self.assertEqual(self.errors(lambda i: i["os"].update(min_version="15.6.1", max_version="26.2")), [])

    def test_range_must_not_be_upside_down(self):
        self.assertTrue(self.errors(lambda i: i["os"].update(min_version="26", max_version="15")))
        self.assertTrue(self.errors(lambda i: i["os"].update(min_version="15.6", max_version="15.2")))

    def test_id_must_match_the_os_family(self):
        self.assertTrue(self.errors(lambda i: i["os"].update(family="windows", min_build=22000, max_build=None)))

    def test_source_is_required(self):
        self.assertTrue(self.errors(lambda i: i.pop("source")))
        self.assertTrue(self.errors(lambda i: i["source"][0].pop("checked")))


if __name__ == "__main__":
    unittest.main()
