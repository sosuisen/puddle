# Puddle

デスクトップに住む、アメーバのマスコットです。画面の上を歩き、明るい場所で眠り、暗い場所では明るい場所を探します。こちらを見つめることはありません。

RustとFreyaで書かれています。もとはTauriで作った試作で、その振る舞いを移植しました。

## 動かし方

```
cargo run -p puddle --release
```

- 終了するには、タスクトレイのアイコンを右クリックして「終了」を選びます。
- 色のセンサーとカーソルの読み取りは、Windowsだけで動きます。ほかのOSでは、いつも明るい場所にいるものとして動きます。

## 構成

| クレート | 役割 |
|---|---|
| `crates/puddle-core` | マスコットの振る舞い。ウィンドウも描画も知らない |
| `crates/puddle` | Freyaのシェル。ウィンドウ、描画、トレイ、OSからの読み取り |

設計は[docs/architecture.md](docs/architecture.md)、機能の一覧は[docs/features.md](docs/features.md)にあります。

## 確かめ方

```
cargo fmt --all
cargo clippy --workspace --all-targets
cargo doc --no-deps --workspace
cargo test --workspace
```

- Clippyとdocの警告は0件にします。
- 公開の関数に`# Errors`と`# Panics`がないと、Clippyがエラーにします。

## Coverage and mutation testing

導入は一度だけ行います。

```
rustup component add llvm-tools-preview
cargo install cargo-llvm-cov --locked
cargo install cargo-mutants --locked
```

```
cargo cov            # ファイルごとの表
cargo cov --html     # target/llvm-cov/html/index.html に行ごとの報告
cargo mutants --list # ミュータントの一覧
```

- `cargo cov`は、行のカバレッジが9割未満だと失敗します。
- 測るのは`puddle-core`だけです。`puddle`（Freyaのシェル）は、ウィンドウを開き、画面に描き、OSから画面の色とカーソルを読むので、ふつうのテストでは動かせません。カバレッジからもミューテーションテストからも外しています。
- ミューテーションテストは、1回20個以下に分けて回します（`cargo mutants --shard 1/30 --sharding round-robin`）。
