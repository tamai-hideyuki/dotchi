//! 順位付けのロジック。入出力（画面・ファイル）には一切触れない。
//! 「どっちが先？」の答え方を引数 `ask` で外から受け取るので、
//! テストでは人間の代わりに決まった答えを返す関数を渡せる。

use std::cmp::Reverse;

/// 総当たり戦をして、勝ち数の多い順に並べた (タスク, 勝ち数) を返す。
///
/// `ask(a, b)` は「a が先なら true」を返す。
/// 勝ち数が同じタスクは、元の並び順を保つ（安定ソート）。
pub fn round_robin<E>(
    tasks: &[String],
    mut ask: impl FnMut(&str, &str) -> Result<bool, E>,
) -> Result<Vec<(String, u32)>, E> {
    let n = tasks.len();
    let mut wins = vec![0u32; n];

    for i in 0..n {
        for j in (i + 1)..n {
            if ask(&tasks[i], &tasks[j])? {
                wins[i] += 1;
            } else {
                wins[j] += 1;
            }
        }
    }

    let mut ranked: Vec<(String, u32)> = tasks.iter().cloned().zip(wins).collect();
    ranked.sort_by_key(|(_, w)| Reverse(*w));
    Ok(ranked)
}

/// n 件の総当たりで必要な質問数。
pub fn match_count(n: usize) -> usize {
    n * n.saturating_sub(1) / 2
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::convert::Infallible;

    fn tasks(names: &[&str]) -> Vec<String> {
        names.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn 好みの順に並ぶ() {
        // 「名前の短いほうが先」と答え続ける人を想定
        let t = tasks(&["ccc", "a", "bb"]);
        let ranked = round_robin(&t, |a, b| Ok::<_, Infallible>(a.len() < b.len())).unwrap();
        let names: Vec<&str> = ranked.iter().map(|(s, _)| s.as_str()).collect();
        assert_eq!(names, ["a", "bb", "ccc"]);
        assert_eq!(ranked[0].1, 2);
    }

    #[test]
    fn 矛盾した回答でも落ちない() {
        // A>B, B>C, C>A のじゃんけん状態 → 全員1勝で元の順のまま
        // 聞かれる順は (A,B) (A,C) (B,C)。A-C 戦は false を返して C の勝ちにする
        let t = tasks(&["A", "B", "C"]);
        let ranked = round_robin(&t, |a, b| {
            Ok::<_, Infallible>(matches!((a, b), ("A", "B") | ("B", "C")))
        })
        .unwrap();
        assert!(ranked.iter().all(|(_, w)| *w == 1));
    }

    #[test]
    fn 質問数() {
        assert_eq!(match_count(0), 0);
        assert_eq!(match_count(1), 0);
        assert_eq!(match_count(7), 21);
    }

    #[test]
    fn 途中のエラーはそのまま返る() {
        let t = tasks(&["A", "B"]);
        let r = round_robin(&t, |_, _| Err("中断"));
        assert_eq!(r, Err("中断"));
    }
}

