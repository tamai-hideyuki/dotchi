//! dotchi — 「どっちが先？」に答えるだけで優先順位が決まる CLI
//!
//! 使い方:
//!   dotchi          今の1位を表示
//!   dotchi rerank   総当たりで全部並べ直す

mod rank;
mod store;

use std::error::Error;
use std::path::Path;

use dialoguer::{Select, theme::ColorfulTheme};
use unicode_width::UnicodeWidthStr;

fn main() -> Result<(), Box<dyn Error>> {
    let path = store::data_path();
    let command = std::env::args().nth(1);

    match command.as_deref() {
        None => show_top(&path),
        Some("list") => list(&path),
        Some("rerank") => rerank(&path),
        Some(other) => {
            eprintln!("不明なコマンド: {other}");
            eprintln!("使い方: dotchi [list | rerank]");
            std::process::exit(2);
        }
    }
}

/// `dotchi`：1位を表示する。
fn show_top(path: &Path) -> Result<(), Box<dyn Error>> {
    let tasks = store::load(path)?;
    match tasks.first() {
        Some(top) => println!("🏆 今やること： {top}"),
        None => print_empty_guide(path),
    }
    Ok(())
}

/// 'dotchi list' : tasks.text の並び＝今の順位をそのまま表示する
fn list(path: &Path) -> Result<(), Box<dyn Error>> {
    let tasks = store::load(path)?;
    let Some((top, rest)) = tasks.split_first() else {
        print_empty_guide(path);
        return Ok(());
    };
    println!("🏆 1. {top}");
    for (i, task) in rest.iter().enumerate() {
        println!(" {:>2}. {task}", i + 2);
    }
    Ok(())
}

/// `dotchi rerank`：総当たりの2択で並べ直し、保存して表示する。
fn rerank(path: &Path) -> Result<(), Box<dyn Error>> {
    let tasks = store::load(path)?;
    if tasks.is_empty() {
        print_empty_guide(path);
        return Ok(());
    }
    if tasks.len() == 1 {
        println!("タスクが1件だけなので比べる相手がいません：{}", tasks[0]);
        return Ok(());
    }

    let total = rank::match_count(tasks.len());
    println!("dotchi — {}件で総当たり戦（全{total}問）\n", tasks.len());

    let theme = ColorfulTheme::default();
    let mut count = 0;
    let ranked = rank::round_robin(&tasks, |a, b| {
        count += 1;
        println!("[ {count} / {total} ]");
        let picked = Select::with_theme(&theme)
            .with_prompt("どっちが先？")
            .items([a, b])
            .default(0)
            .interact()?;
        Ok::<bool, dialoguer::Error>(picked == 0)
    })?;

    let ordered: Vec<String> = ranked.iter().map(|(t, _)| t.clone()).collect();
    store::save(path, &ordered)?;

    print_ranking(&ranked);
    println!("\n{} に保存しました", path.display());
    Ok(())
}

/// 順位表。日本語は1文字が半角2つ分の幅なので、文字数ではなく表示幅で揃える。
fn print_ranking(ranked: &[(String, u32)]) {
    let (top, top_wins) = &ranked[0];
    println!("\n🏆 今やること： {top}  （{top_wins}勝）\n");

    let width = ranked.iter().map(|(t, _)| t.width()).max().unwrap_or(0);
    for (i, (task, wins)) in ranked.iter().enumerate().skip(1) {
        let pad = " ".repeat(width - task.width());
        println!("  {:>2}. {task}{pad}  {wins}勝", i + 1);
    }
}

fn print_empty_guide(path: &Path) {
    println!("タスクがありません。");
    println!("{} に1行1タスクで書いてから `dotchi rerank` してください。", path.display());
}

