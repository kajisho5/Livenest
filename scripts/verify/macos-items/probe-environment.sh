#!/bin/bash
# Livenest 検証用（macOS）：項目の定義を決めるための下調べ。GitHub Actions の使い捨ての環境でだけ動かす。
#
#   - 読むだけの確認がほとんど。変える確認は、終わりに必ず元に戻す（戻せなかったら終了コード 1）
#   - 一時的に作るユーザー（管理者ではない）は、終わりに必ず消す
#   - 利用者のPCでは動かさない
#
# 失敗をごまかさない。コマンドが失敗したら、その出力と終了コードをそのまま出す。

set -u
FAILED=0
TEST_USER="lnverify"

section() { printf '\n##### %s #####\n' "$1"; }
note() { printf '  %s\n' "$1"; }

# コマンドを実行して、出力と終了コードをそのまま出す。終了コードで止めない（下調べなので、失敗も結果）。
run() {
  printf '  > %s\n' "$*"
  local out code
  out=$("$@" 2>&1)
  code=$?
  if [ -n "$out" ]; then printf '%s\n' "$out" | sed 's/^/    /'; fi
  printf '    (exit code %s)\n' "$code"
  return 0
}

# 「AC Power:」のまとまりから、設定の値を1つ読む。なければ空。
pmset_ac() {
  pmset -g custom | awk -v key="$1" '
    /^[A-Za-z].*:$/ { section = $0 }
    section == "AC Power:" && $1 == key { print $2 }'
}

section "A. environment"
run sw_vers
run uname -m
run sysctl -n hw.model
note "> system_profiler SPHardwareDataType (serial number and UUID lines removed)"
system_profiler SPHardwareDataType 2>&1 | grep -v -i -E 'serial|uuid|udid' | sed 's/^/    /'
run id -un
run dseditgroup -o checkmember -m "$(id -un)" admin
note "tools that come with macOS:"
for tool in pmset defaults systemsetup softwareupdate fdesetup sysadminctl system_profiler profiles scutil caffeinate; do
  path=$(command -v "$tool" 2>/dev/null)
  printf '    %-16s %s\n' "$tool" "${path:-not found}"
done

section "B. pmset: what it shows"
run pmset -g custom
run pmset -g cap
run pmset -g
run pmset -g ps
note "> man pmset (the SETTING and SETTINGS parts, as installed on this machine)"
man pmset 2>/dev/null | col -bx | awk '/^SETTING/ { on = 1 } /^GETTING/ { on = 0 } on' | sed 's/^/    /'

section "C. pmset: can a change be made without sudo? (signed-in user, member of admin)"
before=$(pmset_ac displaysleep)
note "displaysleep (AC Power) before: '${before}'"
if [ -z "$before" ]; then
  note "displaysleep is not shown for AC Power; nothing is tried"
else
  if [ "$before" = "7" ]; then try=8; else try=7; fi
  run pmset -c displaysleep "$try"
  after=$(pmset_ac displaysleep)
  note "displaysleep (AC Power) after the attempt without sudo: '${after}'"
  if [ "$after" != "$before" ]; then
    note "the value changed without sudo; putting it back"
    run sudo pmset -c displaysleep "$before"
    restored=$(pmset_ac displaysleep)
    note "displaysleep (AC Power) after putting it back: '${restored}'"
    if [ "$restored" != "$before" ]; then note "NG: could not put the value back"; FAILED=1; fi
  fi
fi

section "D. a user who is not an administrator: read, and try to change"
password=$(openssl rand -base64 24)
note "> sudo sysadminctl -addUser ${TEST_USER} -password (random, not shown)"
sudo sysadminctl -addUser "$TEST_USER" -password "$password" 2>&1 | sed 's/^/    /'
unset password
if id "$TEST_USER" >/dev/null 2>&1; then
  run dseditgroup -o checkmember -m "$TEST_USER" admin
  run sudo -u "$TEST_USER" pmset -g custom
  run sudo -u "$TEST_USER" pmset -g cap
  before=$(pmset_ac displaysleep)
  if [ -n "$before" ]; then
    if [ "$before" = "7" ]; then try=8; else try=7; fi
    run sudo -u "$TEST_USER" pmset -c displaysleep "$try"
    after=$(pmset_ac displaysleep)
    note "displaysleep (AC Power) before: '${before}', after the attempt by ${TEST_USER}: '${after}'"
    if [ "$after" != "$before" ]; then
      run sudo pmset -c displaysleep "$before"
      restored=$(pmset_ac displaysleep)
      note "displaysleep (AC Power) after putting it back: '${restored}'"
      if [ "$restored" != "$before" ]; then note "NG: could not put the value back"; FAILED=1; fi
    fi
  fi
  run sudo -u "$TEST_USER" systemsetup -getusingnetworktime
  run sudo -u "$TEST_USER" fdesetup status
  run sudo -u "$TEST_USER" softwareupdate --schedule
  run sudo -u "$TEST_USER" profiles status -type enrollment
  note "> sudo sysadminctl -deleteUser ${TEST_USER}"
  sudo sysadminctl -deleteUser "$TEST_USER" 2>&1 | sed 's/^/    /'
  if id "$TEST_USER" >/dev/null 2>&1; then note "NG: the temporary user is still there"; FAILED=1; else note "the temporary user is gone"; fi
else
  note "NG: could not create the temporary user; this part was not exercised"
  FAILED=1
fi

section "E. time"
run systemsetup -getusingnetworktime
run sudo systemsetup -getusingnetworktime
run sudo systemsetup -getnetworktimeserver

section "F. power settings as systemsetup shows them (for comparison with pmset)"
run sudo systemsetup -getcomputersleep
run sudo systemsetup -getdisplaysleep
run sudo systemsetup -getharddisksleep
run sudo systemsetup -getrestartpowerfailure

section "G. software update"
run softwareupdate --schedule
note "> man softwareupdate (lines about --schedule, as installed on this machine)"
man softwareupdate 2>/dev/null | col -bx | grep -i -A3 -e '--schedule' | sed 's/^/    /'
note "for reference only (this file is not described on Apple's pages as the place to read the setting):"
run defaults read /Library/Preferences/com.apple.SoftwareUpdate

section "H. automatic login and FileVault"
run fdesetup status
note "for reference only (not described on Apple's pages as a way to read the setting):"
run sysadminctl -autologin status
run defaults read /Library/Preferences/com.apple.loginwindow autoLoginUser

section "I. screen saver"
note "for reference only (Apple documents the key idleTime for configuration profiles, not for this command):"
run defaults -currentHost read com.apple.screensaver idleTime
run defaults -currentHost read com.apple.screensaver

section "J. displays"
run system_profiler SPDisplaysDataType

section "K. managed by an organization?"
run profiles status -type enrollment
run ls -la "/Library/Managed Preferences"

printf '\n'
if [ "$FAILED" -ne 0 ]; then
  echo "probe finished: something could not be put back or cleaned up (see NG above)"
  exit 1
fi
echo "probe finished: everything that was changed was put back"
