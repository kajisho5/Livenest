#!/usr/bin/env python3
"""Livenest 検証用（macOS）：items/macos/*.json に書いた読み方と、手で行う手順のコマンドを、そのまま実際に動かす。

  --mode read   読むだけ。何も変えない。
  --mode full   読む → 手順のコマンドで変える → 読む → 戻す → 読む。使い捨ての環境（GitHub Actions）でだけ使う。

macOS の項目は、どれも「手で行う項目」。Livenest は自分では変えない。
full は、手順に書いたコマンド（apply.command）が本当に動き、元に戻せることを確かめるためのもの。
失敗をごまかさない。読めなかった、狙った値にならなかった、元に戻らなかった、のどれかがあれば終了コード 1。
標準ライブラリだけで動く。
"""
import argparse
import json
import pathlib
import platform
import subprocess
import sys

# 変える確認のとき、いまの値がすでに配信向けの値と同じ項目は、いったんこの値にしてから確かめる。
# （同じ値を書くだけでは、変わったことが確かめられないため）
ALT_VALUES = {
    "mac.power.sleep-never-ac": 30,
    "mac.power.display-never-off-ac": 10,
    "mac.power.disk-never-off-ac": 10,
    "mac.power.restart-after-power-failure": 0,
    "mac.power.power-nap-off": 1,
}


def show(text):
    print(text, flush=True)


def run(command):
    """コマンドを実行して、出力と終了コードをそのまま出す。"""
    show("    > " + " ".join(command))
    done = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, check=False)
    for line in done.stdout.splitlines():
        if line.strip():
            show("      " + line.rstrip())
    show(f"      (exit code {done.returncode})")
    return done.returncode, done.stdout


def sections(text):
    """pmset -g custom / -g cap の出力を、見出し（「AC Power:」など）ごとの行に分ける。"""
    result = {}
    current = None
    for line in text.splitlines():
        if not line.strip():
            continue
        if not line.startswith(" ") and line.rstrip().endswith(":"):
            current = line.rstrip()[:-1]
            result[current] = []
        elif current is not None:
            result[current].append(line.strip())
    return result


def snapshot():
    """pmset -g custom の全体を、{電源: {設定: 値}} で返す。確認の前後を比べるために使う。"""
    done = subprocess.run(["pmset", "-g", "custom"], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, check=False)
    if done.returncode != 0:
        return None
    result = {}
    for source, lines in sections(done.stdout).items():
        result[source] = {}
        for line in lines:
            name, _, value = line.rpartition(" ")
            result[source][name.strip()] = value
    return result


def show_side_effects(before, after, declared):
    """確認の前後で、pmset -g custom の出力に違いが残っていないかを出す。

    declared は、動かした項目の定義（apply.leaves.lines）が「このコマンドのあとに残る」と書いている行の名前。
    定義に書かれていない違いが1つでも残っていれば True（失敗）。定義に書かれている違いも、必ず出力に出す。
    """
    show("")
    show("=== pmset -g custom: before the checks and after everything was put back ===")
    if before is None or after is None:
        show("  NG: pmset -g custom could not be read, so the two could not be compared")
        return True
    differences = []
    for source in sorted(set(before) | set(after)):
        old = before.get(source, {})
        new = after.get(source, {})
        for name in sorted(set(old) | set(new)):
            if old.get(name) != new.get(name):
                differences.append((source, name, f"  {source}: {name}: before '{old.get(name, '(not shown)')}', after '{new.get(name, '(not shown)')}'"))
    if not differences:
        show("  no difference")
        return False
    unexpected = False
    for source, name, line in differences:
        if name in declared:
            show(line + "  <- left behind; the item definition says so (apply.leaves)")
        else:
            show(line + "  <- NOT put back, and no item definition says so")
            unexpected = True
    return unexpected


def version_in_range(os_field):
    """このMacの macOS のバージョンが、項目の範囲に入っているか。"""
    here = tuple(int(part) for part in platform.mac_ver()[0].split("."))

    def key(text):
        return tuple(int(part) for part in text.split("."))

    low = key(os_field["min_version"])
    if here[: len(low)] < low:
        return False
    high = os_field["max_version"]
    if high is not None and here[: len(key(high))] > key(high):
        return False
    return True


def read_pmset(read):
    """戻り値：(状態, 値)。状態は read / not-applicable / failed。"""
    source = read["power_source"]
    setting = read["setting"]
    code, out = run(read["capability_command"].split())
    if code != 0:
        return "failed", f"{read['capability_command']} exited with code {code}"
    capabilities = sections(out).get("Capabilities for " + source)
    if capabilities is None:
        return "not-applicable", f"this Mac has no '{source}' power source in pmset -g cap"
    if setting not in capabilities:
        return "not-applicable", f"'{setting}' is not in 'Capabilities for {source}'"
    code, out = run(read["command"].split())
    if code != 0:
        return "failed", f"{read['command']} exited with code {code}"
    for line in sections(out).get(source, []):
        parts = line.split()
        if parts[0] == setting and len(parts) == 2:
            try:
                return "read", int(parts[1])
            except ValueError:
                return "failed", f"'{setting}' has a value that is not a number: {parts[1]}"
    return "failed", f"'{setting}' is a capability of this Mac but is not shown under '{source}:'"


def read_item(item):
    read = item["read"]
    if read["kind"] == "none":
        return "cannot-check", None
    if read["kind"] == "pmset-custom":
        return read_pmset(read)
    return "failed", f"unknown read.kind '{read['kind']}'"


def describe(state, value):
    if state == "read":
        return f"READ -> {value}"
    if state == "cannot-check":
        return "READ -> cannot check (steps-only item: there is no value to read)"
    if state == "not-applicable":
        return f"READ -> not applicable ({value})"
    return f"READ -> FAILED ({value})"


def exercise(item, before):
    """手順のコマンドで変える → 読む → 戻す → 読む。うまくいけば True。"""
    apply = item["apply"]
    want = item["want"]["value"]
    setting = item["read"]["setting"]
    expected_command = f"sudo pmset -c {setting} {want}"
    if apply.get("command") != expected_command:
        show(f"  NG: apply.command is '{apply.get('command')}', expected '{expected_command}'")
        return False

    ok = True
    restore_to = before
    if before == want:
        alt = ALT_VALUES[item["id"]]
        show(f"  (the value is already the wanted value; set it to {alt} first so that a change can be seen)")
        code, _ = run(["sudo", "pmset", "-c", setting, str(alt)])
        state, value = read_item(item)
        show("  " + describe(state, value))
        if code != 0 or state != "read" or value != alt:
            show("  NG: could not set the starting value")
            return False

    show(f"  APPLY by the command in the steps (wanted value: {want})")
    code, _ = run(expected_command.split())
    state, value = read_item(item)
    show("  " + describe(state, value))
    if code != 0 or state != "read" or value != want:
        show("  NG: the value did not become the wanted value")
        ok = False

    show(f"  UNDO by the command in the steps (previous value: {restore_to})")
    code, _ = run(["sudo", "pmset", "-c", setting, str(restore_to)])
    state, value = read_item(item)
    show("  " + describe(state, value))
    if code != 0 or state != "read" or value != restore_to:
        show("  NG: the value was NOT put back")
        ok = False
    return ok


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--items-dir", required=True)
    parser.add_argument("--mode", choices=["read", "full"], default="read")
    parser.add_argument("--result-path")
    args = parser.parse_args()

    show(f"macOS {platform.mac_ver()[0]}, {platform.machine()}")
    show(f"Mode: {args.mode}")
    failed = False
    results = []
    before_all = snapshot() if args.mode == "full" else None
    declared = set()
    for path in sorted(pathlib.Path(args.items_dir).glob("*.json")):
        item = json.loads(path.read_text(encoding="utf-8"))
        show(f"=== {item['id']} ===")
        entry = {"id": item["id"]}
        if not version_in_range(item["os"]):
            show(f"  out of range for this macOS (the item covers {item['os']['min_version']} to {item['os']['max_version']}): shown as unknown, nothing is read")
            entry["state"] = "out-of-range"
            results.append(entry)
            continue
        state, value = read_item(item)
        show("  " + describe(state, value))
        entry["state"] = state
        entry["value"] = value
        if state == "failed":
            failed = True
        elif args.mode == "full":
            if state == "read":
                entry["exercised"] = exercise(item, value)
                declared.update(item["apply"].get("leaves", {}).get("lines", []))
                if not entry["exercised"]:
                    failed = True
            else:
                show("  nothing is changed")
        results.append(entry)

    if args.mode == "full":
        # 項目の値は戻っても、ほかの行が変わったままなら「元に戻った」とは言えない。違いが残れば失敗にする。
        if show_side_effects(before_all, snapshot(), declared):
            show("  NG: something is different from before, and no item definition says that it stays")
            failed = True

    if args.result_path:
        pathlib.Path(args.result_path).write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")
    show("")
    show("RESULT: FAILED" if failed else "RESULT: ok")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
