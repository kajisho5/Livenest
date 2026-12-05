//! Livenest の中核。
//!
//! 項目の定義の読み込み、いまの値との比べ方、変える計画、記録、元に戻す計画、報告を受け持つ。
//! 判断はすべてここで行い、OSには触らない（設計書 8 章）。
//! 中身は ROADMAP の M1 以降のイシューで足す。

pub mod compare;
pub mod display;
pub mod drift;
pub mod flow;
pub mod helper;
pub mod items;
pub mod plan;
pub mod record;
pub mod report;
pub mod revert;
