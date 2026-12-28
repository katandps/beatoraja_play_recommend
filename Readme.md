# Beatoraja Play Recommend

Beatoraja のプレイデータを解析してフォーマットする

## レスポンススキーマ

`cargo run -p schema --bin generate_schema` で API のレスポンス型の JSON Schema を
`target/schemas` に出力できます。

## 開発準備

libmysqlclient が必要

- MacOS

```sh
brew install mysql llvm
```

Homebrew の LLVM が自動検出されない場合は、`LIBCLANG_PATH="$(brew --prefix llvm)/lib"` を設定してください。

- Ubuntu / Debian

```sh
sudo apt install default-libmysqlclient-dev libclang-dev
```

`libclang` は libmysqlclient のバインディング生成に使われます。

デプロイ用 Docker イメージは `Cargo.lock` に記録された依存関係でビルドされます。
依存関係を更新するときは `Cargo.lock` も更新してください。

## 開発中

## 起動

```sh
docker compose run --service-ports --build --remove-orphans app bash
```

関連コンテナも起動しつつ、rust image の中に入る

Rust のコンパイル結果は Docker volume に保存されるため、初回ビルド後は `target` と取得済み crate のキャッシュを再利用できる。

キャッシュを作り直したい場合は、関連コンテナを停止してから以下を実行する。

```sh
docker compose down --volumes
```

### Docker network の作成に失敗する場合

`DOCKER-FORWARD` が無いというエラーで起動できない場合は、Docker の iptables chain が壊れている可能性がある。
Docker デーモンを再起動してから、もう一度起動コマンドを実行する。

```sh
sudo systemctl restart docker
docker compose run --service-ports --build --remove-orphans app bash
```

WSL や Docker Desktop を使っている場合は、Docker Desktop か WSL 自体を再起動する。
