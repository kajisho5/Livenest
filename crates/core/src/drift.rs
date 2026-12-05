//! Livenest が変えたあとで、値が配信向けでなくなった項目（設計書 6.1）。
//!
//! - 記録を読み、いまの値と比べるだけ。何も変えない
//! - 出すのは、いまの状態が「変えたほうがよい」で、Livenest が最後に変えた値（まだ戻していないもの）と、いまの値が違う項目
//! - 値の入れ物（電源プラン）が記録と違う項目は出さない。いまの値は別のプランの値なので比べられない
//! - 理由（Windows の更新、手で変えた、など）は分からないので言わない

use serde_json::Value;

use crate::compare::{same, Checked, Reader, State};
use crate::flow::Place;
use crate::record::{Action, History, ResultKind};
use crate::revert::reverted_by;

/// 変えたあとで戻った項目1つ。
#[derive(Debug, Clone, PartialEq)]
pub struct Drift {
    pub item: String,
    /// Livenest が変えた記録の場所とまとまり
    pub place: Place,
    pub session: String,
    /// 変えた日時（記録のまま。RFC 3339）
    pub time: String,
    /// Livenest が変えたあとの値
    pub after: Value,
    /// いまの値
    pub now: Value,
}

/// 変えたあとで戻った項目を探す。`checked` は、いま読んだ結果（中核の `check`）。
/// 記録は、読めたものだけを渡す（読めなかった記録の項目は出さない。理由は記録の画面で出す）。
pub fn drifted(
    checked: &[Checked<'_>],
    histories: &[(Place, &History)],
    reader: &mut dyn Reader,
) -> Vec<Drift> {
    let mut found = Vec::new();
    for c in checked {
        if c.state != State::ShouldChange {
            continue;
        }
        let Some(now) = &c.value else { continue };
        let Some((place, session, change)) = last_change(histories, &c.item.id) else {
            continue;
        };
        if same(now, &change.after) {
            continue;
        }
        if let Some(recorded) = &change.container {
            match reader.container(c.item) {
                Ok(Some(container)) if &container == recorded => {}
                // 別のプラン、または読めない：比べられないので出さない
                _ => continue,
            }
        }
        found.push(Drift {
            item: c.item.id.clone(),
            place,
            session: session.id.clone(),
            time: session.time.clone(),
            after: change.after.clone(),
            now: now.clone(),
        });
    }
    found
}

/// その項目を Livenest が最後に変えた記録（変えた結果が「変えた」で、まだ戻していないもの）。
/// 機材ごとの項目は Livenest が変えないので見ない。
fn last_change<'h>(
    histories: &[(Place, &'h History)],
    item: &str,
) -> Option<(
    Place,
    &'h crate::record::SessionLog,
    &'h crate::record::ChangeLog,
)> {
    let mut last: Option<(Place, &crate::record::SessionLog, &crate::record::ChangeLog)> = None;
    for (place, history) in histories {
        for session in history.sessions() {
            if session.action != Action::Change {
                continue;
            }
            for change in &session.changes {
                let changed = change.item == item
                    && change.device.is_none()
                    && matches!(change.result.as_ref().map(|r| r.kind), Some(ResultKind::Changed));
                if !changed || reverted_by(history, &session.id, change).is_some() {
                    continue;
                }
                // 日時はどちらの記録も UTC の同じ書き方なので、文字の順で比べられる。同じ場所の中では、あとに書いたほうが新しい
                let newer = match &last {
                    None => true,
                    Some((_, s, _)) => session.time >= s.time,
                };
                if newer {
                    last = Some((*place, session, change));
                }
            }
        }
    }
    last
}
