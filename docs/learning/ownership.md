# 所有権と借用

## String と &str
- そもそもこの二つの違いは？
    - String はデータを所有する。&strは誰かの文字列を借りているだけ
- 関数の引数はどちらにすることが多い？
    - 読むだけなら &str。Stringからも文字列リテラルからも渡せる

## 借りたものは返せない（store.rsのload）
```rust
let text = fs::read_to_string(path)?; // textが所有者
Ok(text
    .lines()    // textを借りた&strが流れる
    .map(String::from)  // ここで所有するStringにコピー
    .collect()
    )
```
- なぜ最後にString::sromが必要なのか
    - textは関数を抜けると破棄される。textを借りた&strをそのまま返すと、破棄済みのデータを指すことになるのでコンパイルエラーになる。Stringにして所有権ごと返す

## スライスで借りる
- round_robin(tasks: &[String], ...)の&[String]は何？
    - Vec<String>の中身を借りて見るだけ（スライス）。呼び出し側のVecはそのまま使い続けられる
- 結果を作る時tasks.iter().cloned()してるのはなぜ？
    - 借りているだけなので、結果として所有するStringを返すにはコピー(clone)が必要

## クロージャと借用
```rust
let mut count = 0;
rank::round_robin(&tasks, [a, b] {
    count +=1 // 外の変数を書き換える
    ...
})
```
- このクロージャはなぜFnMut？
    - 外のcountを書き換える（可変で借りる）から。読むだけならFnだけで済む

## Optionの中身を借りる
- commands.as_deref()は何をしているのか
    - Option<String>をOption<&str>に変える。中身を借りた形にすると"rerank"のような文字列リテラルとmatchできる

