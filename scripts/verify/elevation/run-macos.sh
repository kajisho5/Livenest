#!/bin/bash
# 記録の置き場所（macOS）の検証（イシュー #3）。
# GitHub Actions の macos-latest（使い捨ての環境）で動かす。手元の Mac では動かさないこと。
# /Library/Application Support/Livenest を作って、終わりに消す。
set -u

DIR="/Library/Application Support/Livenest"
REC="$DIR/changes.jsonl"
fails=0
section() { echo; echo "===== $1 ====="; }
check() { if [ "$2" = "0" ]; then echo "PASS  $1"; else echo "FAIL  $1"; fails=$((fails+1)); fi; }
show() { echo "> $*"; }
# 失敗するはずの操作。失敗したら 0、通ってしまったら 1 を返す。
must_fail() { if "$@" 2>&1; then return 1; else return 0; fi; }

section "0. Environment"
show "sw_vers"; sw_vers
show "id"; id
show "sudo -n true (does this runner have sudo without a password?)"
if sudo -n true 2>/dev/null; then echo "yes: sudo works without a password here (a real Mac asks for one)"; else echo "no"; fi
show 'ls -ld "/Library/Application Support"'; ls -ld "/Library/Application Support"

section "1. Without sudo, the folder cannot be created"
if [ -e "$DIR" ]; then echo "already exists: $DIR"; check "record folder does not exist yet" 1; else check "record folder does not exist yet" 0; fi
show "mkdir \"$DIR\""
must_fail mkdir "$DIR"; check "mkdir without sudo is refused" $?

section "2. With sudo: owner root, others read-only"
show "sudo install -d -o root -g wheel -m 755 \"$DIR\""
sudo install -d -o root -g wheel -m 755 "$DIR"; check "created with sudo" $?
show "sudo sh -c 'umask 022; printf ... >> changes.jsonl'"
sudo sh -c "umask 022; printf '%s\n' '{\"run\":\"run-0001\",\"item\":\"verify.sample-a\",\"phase\":\"before\"}' >> '$REC'"; check "record written with sudo" $?
show "ls -lde \"$DIR\" \"$REC\""; ls -lde "$DIR" "$REC"
show "stat -f '%Su:%Sg %Sp' ..."; stat -f '%N  %Su:%Sg %Sp' "$DIR" "$REC"
[ "$(stat -f '%Su:%Sg %Lp' "$DIR")" = "root:wheel 755" ]; check "folder is root:wheel 755" $?
[ "$(stat -f '%Su:%Sg %Lp' "$REC")" = "root:wheel 644" ]; check "record is root:wheel 644" $?

section "3. What the ordinary user can and cannot do"
before=$(shasum -a 256 "$REC" | cut -d' ' -f1)
show "cat \"$REC\""; cat "$REC"; check "ordinary user can read the record" $?
show "append";    must_fail sh -c "echo forged >> '$REC'";       check "cannot append to the record" $?
show "overwrite"; must_fail sh -c "echo forged > '$REC'";        check "cannot overwrite the record" $?
show "create";    must_fail touch "$DIR/planted.txt";            check "cannot create a file in the folder" $?
show "mkdir";     must_fail mkdir "$DIR/planted";                check "cannot create a subfolder" $?
show "rename";    must_fail mv "$REC" "$DIR/moved.jsonl";        check "cannot rename the record" $?
show "delete";    must_fail rm -f "$REC";                        check "cannot delete the record" $?
after=$(shasum -a 256 "$REC" | cut -d' ' -f1)
[ "$before" = "$after" ]; check "record unchanged" $?

section "4. For reference: one system setting, read and write without sudo"
show "pmset -g (first lines)"; pmset -g 2>&1 | head -12
cur=$(pmset -g 2>/dev/null | awk '$1=="displaysleep"{print $2; exit}')
if [ -n "${cur:-}" ]; then
  show "pmset -a displaysleep $cur  (the same value it already has)"
  must_fail pmset -a displaysleep "$cur"; check "pmset refuses to write without root" $?
else
  echo "displaysleep is not listed on this machine; the write attempt was skipped (not verified)"
fi

section "Cleanup"
sudo rm -rf "$DIR" && echo "removed $DIR"

section "Result"
if [ "$fails" -gt 0 ]; then echo "$fails check(s) FAILED"; exit 1; fi
echo "all checks passed"
