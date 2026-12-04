#!/usr/bin/env python3
"""Livenest: items/ の JSON が、設計書 5.1 の決まりを守っているかを確かめる。

確かめること:
  - 5.1 の欄（id, os, title, why, source, read, want, apply, revert, needs, risk）がすべてある
  - source に根拠URL（https）と確認日（YYYY-MM-DD）がある
  - 自動の apply があるなら revert がある。手で行う項目（apply.kind = manual）には手順がある
  - 機材ごとの項目（each）には、kind・filter・key・label がある
  - 手順だけの項目（read.kind = none）は、確かめられないことを定義と名前に書いていて、自動の変え方を持たない
  - id が重ならない。ファイル名が id と同じ
  - OSのバージョンの範囲がある。Windows はビルド番号（min_build・max_build）、macOS はバージョン（min_version・max_version）
  - 人が読む文は、英語と日本語の両方がある
  - 日本語の文に「版」を使っていない

使い方: python3 check_items.py items/windows [items/macos ...]
標準ライブラリだけで動く。
"""
import datetime
import json
import pathlib
import re
import sys

REQUIRED = ["id", "os", "title", "why", "source", "read", "want", "apply", "revert", "needs", "risk"]
OS_FAMILIES = {"windows", "macos"}
ID_PATTERN = re.compile(r"^(win|mac)\.[a-z0-9]+(?:-[a-z0-9]+)*\.[a-z0-9]+(?:-[a-z0-9]+)*$")
ID_PREFIX = {"windows": "win.", "macos": "mac."}
# macOS のバージョン。「15」「15.6」「15.6.1」の形。数字だけの「15」は、15 で始まるすべてのバージョンを指す。
MACOS_VERSION = re.compile(r"^[0-9]+(?:\.[0-9]+){0,2}$")
RESTART = {"none", "sign-out", "restart"}
EACH_KINDS = {"audio-endpoint", "network-adapter", "usb-hub", "display"}
# 手順だけの項目の名前に、必ず入れる言葉（画面で「確かめられない」と分かるように）
CANNOT_CHECK_EN = "cannot check"
CANNOT_CHECK_JA = "確かめられない"
BANNED_JA = "版"  # 「バージョン」と書く決まりの字


def is_text(value):
    """英語と日本語の両方がある文か。"""
    return (
        isinstance(value, dict)
        and set(value.keys()) == {"en", "ja"}
        and all(isinstance(value[k], str) and value[k].strip() for k in ("en", "ja"))
    )


def is_number(value):
    """整数か（true・false は数として扱わない）。"""
    return isinstance(value, int) and not isinstance(value, bool)


def version_key(text):
    """「15.6」を (15, 6) にする。比べるために使う。"""
    return tuple(int(part) for part in text.split("."))


def check_macos_range(os_field):
    """macOS のバージョンの範囲。下限は必須。上限は、バージョンか null（上限なし）。"""
    errors = []
    low = os_field.get("min_version")
    low_ok = isinstance(low, str) and bool(MACOS_VERSION.match(low))
    if not low_ok:
        errors.append("os.min_version must be a macOS version such as '15' or '15.6' (the range of OS versions is required)")
    if "max_version" not in os_field:
        errors.append("os.max_version must be a macOS version or null")
        return errors
    high = os_field["max_version"]
    if high is None:
        return errors
    if not (isinstance(high, str) and MACOS_VERSION.match(high)):
        errors.append("os.max_version must be a macOS version or null")
    elif low_ok:
        # 「15」は 15 で始まるすべてを指すので、同じ長さにそろえてから比べる
        size = min(len(version_key(low)), len(version_key(high)))
        if version_key(low)[:size] > version_key(high)[:size]:
            errors.append("os.min_version must not be later than os.max_version")
    return errors


def walk_text(node, path, errors):
    """en か ja を持つものは、必ず両方を持つ。日本語に禁止の字がない。"""
    if isinstance(node, dict):
        if "en" in node or "ja" in node:
            if not is_text(node):
                errors.append(f"{path}: needs both 'en' and 'ja' as non-empty text")
            elif BANNED_JA in node["ja"]:
                errors.append(f"{path}.ja: uses the banned character U+7248 (write バージョン)")
            return
        for key, value in node.items():
            walk_text(value, f"{path}.{key}", errors)
    elif isinstance(node, list):
        for index, value in enumerate(node):
            walk_text(value, f"{path}[{index}]", errors)


def check_item(item, filename):
    errors = []
    if not isinstance(item, dict):
        return ["the file must hold one JSON object"]
    for field in REQUIRED:
        if field not in item:
            errors.append(f"missing field '{field}'")
    if errors:
        return errors

    item_id = item["id"]
    if not isinstance(item_id, str) or not ID_PATTERN.match(item_id):
        errors.append(f"id '{item_id}' does not match <os>.<group>.<name>")
    elif filename != item_id + ".json":
        errors.append(f"file name must be '{item_id}.json'")

    os_field = item["os"]
    if not isinstance(os_field, dict) or os_field.get("family") not in OS_FAMILIES:
        errors.append("os.family must be 'windows' or 'macos'")
    else:
        family = os_field["family"]
        if family == "windows":
            if not is_number(os_field.get("min_build")):
                errors.append("os.min_build must be a number (the range of OS versions is required)")
            if "max_build" not in os_field or not (os_field["max_build"] is None or is_number(os_field["max_build"])):
                errors.append("os.max_build must be a number or null")
        else:
            errors.extend(check_macos_range(os_field))
        if isinstance(item_id, str) and not item_id.startswith(ID_PREFIX[family]):
            errors.append(f"an item with os.family '{family}' must have an id that starts with '{ID_PREFIX[family]}'")

    for field in ("title", "why", "risk"):
        if not is_text(item[field]):
            errors.append(f"{field} needs both 'en' and 'ja'")

    sources = item["source"]
    if not isinstance(sources, list) or not sources:
        errors.append("source must be a non-empty list")
    else:
        for index, source in enumerate(sources):
            where = f"source[{index}]"
            if not isinstance(source, dict):
                errors.append(f"{where} must be an object")
                continue
            url = source.get("url")
            if not isinstance(url, str) or not url.startswith("https://"):
                errors.append(f"{where}.url must be an https URL")
            checked = source.get("checked")
            try:
                datetime.date.fromisoformat(checked)
            except (TypeError, ValueError):
                errors.append(f"{where}.checked must be a date (YYYY-MM-DD)")
            if not is_text(source.get("says")):
                errors.append(f"{where}.says needs both 'en' and 'ja'")
        if not any(isinstance(s, dict) and s.get("official") is True for s in sources):
            errors.append("at least one source must be official (official: true)")

    read = item["read"]
    if not isinstance(read, dict) or not isinstance(read.get("kind"), str):
        errors.append("read.kind is required")

    steps_only = isinstance(read, dict) and read.get("kind") == "none"
    if steps_only:
        if not is_text(read.get("cannot_check")):
            errors.append("a steps-only item needs read.cannot_check in 'en' and 'ja'")
        title = item["title"]
        if is_text(title) and (CANNOT_CHECK_EN not in title["en"].lower() or CANNOT_CHECK_JA not in title["ja"]):
            errors.append(f"the title of a steps-only item must say '{CANNOT_CHECK_EN}' (en) and '{CANNOT_CHECK_JA}' (ja)")
        if not (isinstance(item["apply"], dict) and item["apply"].get("kind") == "manual"):
            errors.append("a steps-only item must have apply.kind 'manual'")
        if "each" in item:
            errors.append("a steps-only item cannot have 'each' (there is nothing to read for each device)")

    if "each" in item:
        each = item["each"]
        if not isinstance(each, dict):
            errors.append("each must be an object")
        else:
            if each.get("kind") not in EACH_KINDS:
                errors.append(f"each.kind must be one of {sorted(EACH_KINDS)}")
            if not isinstance(each.get("filter"), dict):
                errors.append("each.filter must be an object (use {} for no filter)")
            for field in ("key", "label"):
                if not isinstance(each.get(field), str) or not each[field].strip():
                    errors.append(f"each.{field} is required")

    want = item["want"]
    if not isinstance(want, dict) or "value" not in want or not isinstance(want.get("profiles"), dict):
        errors.append("want needs 'value' and 'profiles'")

    apply = item["apply"]
    revert = item["revert"]
    if apply is None:
        errors.append("apply must not be null (use kind 'manual' for an item that is done by hand)")
    elif not isinstance(apply, dict) or not isinstance(apply.get("kind"), str):
        errors.append("apply.kind is required")
    elif apply["kind"] == "manual":
        if not is_text(apply.get("steps")):
            errors.append("a manual item needs apply.steps in 'en' and 'ja'")
        if revert is not None:
            errors.append("a manual item must not have revert")
    else:
        if not isinstance(revert, dict) or not isinstance(revert.get("kind"), str):
            errors.append("an item with apply must have revert")

    needs = item["needs"]
    if not isinstance(needs, dict):
        errors.append("needs must be an object")
    else:
        admin = needs.get("admin")
        if not isinstance(admin, dict) or not all(isinstance(admin.get(k), bool) for k in ("read", "apply")):
            errors.append("needs.admin.read and needs.admin.apply must be true or false")
        if needs.get("restart") not in RESTART:
            errors.append(f"needs.restart must be one of {sorted(RESTART)}")

    walk_text(item, "item", errors)
    return errors


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    seen = {}
    failed = False
    count = 0
    for directory in argv[1:]:
        files = sorted(pathlib.Path(directory).glob("*.json"))
        if not files:
            print(f"NG  {directory}: no JSON files")
            failed = True
        for path in files:
            count += 1
            try:
                item = json.loads(path.read_text(encoding="utf-8"))
            except (OSError, ValueError) as error:
                print(f"NG  {path}: cannot read as JSON: {error}")
                failed = True
                continue
            errors = check_item(item, path.name)
            item_id = item.get("id") if isinstance(item, dict) else None
            if isinstance(item_id, str):
                if item_id in seen:
                    errors.append(f"id '{item_id}' is also used in {seen[item_id]}")
                else:
                    seen[item_id] = str(path)
            if errors:
                failed = True
                print(f"NG  {path}")
                for error in errors:
                    print(f"      - {error}")
            else:
                print(f"OK  {path}")
    print(f"{count} files checked, {'FAILED' if failed else 'all passed'}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
