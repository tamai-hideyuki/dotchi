- ファイル構成
```
src/
|-main.rs 画面とコマンドの振り分け
|-rank.rs 順位付けのロジック（画面にもファイルにも触れない）
|-store.rs tasks.txtの読み書き
```

- 役割ごとにファイルを分けたのは、非機能要件の「ロジックを入出力から分けてテストできるようにする」を満たすため

## 動かし方
```bash
# テストを実行
cargo test

# ダミーデータを使って rerank を試す
DOTCHI_FILE=./tasks.example.txt cargo run -- rerank

# 本番データの data/tasks.txt を使って rerank する
cargo run -- rerank

# 今すべきことの一位を表示する
cargo run

# 優先順位付け後の一覧をリスト表示する
cargo run -- list
```

