# cargo test

## 仕組み
- cargo testを実行すると起こること
    - #[cfg(test)]のコードも含めてコンパイルし、main()の代わりに「テストランナー」の実行を待って、#[test]関数を一つづつ実行する
- テストの合否はどう決まる？
    - panicしたら失敗、最後まで終われば成功。　assert/assert_eq! は条件を満たさないとpublicにする
- #[cfg(test)]は何をする？
    - cargo testの時だけコンパイルされる。cargo buildの成果物には入らない
- テストモジュールのuse::super::*とは一体？
    - 親モジュールの中身を取り込む。非公開(pubなし)の関数もテストできる

## 書き方
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 質問数() {
        assert_eq!(match_count(7), 21);
    }
}
```
- assert_eq!(実際, 期待) は失敗時に両方の値を表示してくれる
- テスト関数名は日本語でもいい

## 並列実行と共有状態
- テストはどう実行される？
    - デフォルトで別スレッド・並列
- 並列だと何に気をつける？
    - ファイル・カレントディレクトリ・環境変数など「共有されるもの」を触ると、テスト同士が干渉する
- dotchiではどう対策したのか？
    - テストごとに別ディレクトリを使う。DOTCHE_FILE環境変数は使わずに、パスを引数で渡すようにした

## テストしやすい設計
- tests/ディレクトリに統合テストを書ける？
    - src/main.rsだけのバイナリクレートでは、main.rsの関数をuseできない。必要になったらロジックをsrc/lib.rsに移す

## よく使うコマンド
```bash
cargo test                      # 全部
cargo test 質問数               # 名前に含む文字で絞る
cargo test -- --show-output     # 成功したテストのprontln!も表示
cargo test -- --test-threads=1  # １つずつ実行
```
- -- より後ろはテストランナーへの引数

