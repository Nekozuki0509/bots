# bots 構成仕様書

2026-12-30 時点。`bots`(`331cb68`)、`nekobus`(`bc2f9c9`)、`nekocord`(`5fce217`)と、これまでの議論をもとにした。
「**案**」と付けた箇所は、この仕様書で提案する内容で、まだ決定していない。

## 1. 全体像

1台のマシン上で複数のプロセス(モジュール)を動かし、NATS で通信する。1つを直して再起動しても、他は止まらない。

```text
Discord ⇄ discord ⇄ NATS(JetStream) ⇄ 機能モジュール A, B, ...
                                            │
                                            └→ SurrealDB(モジュールごとに別のデータベース)
```

| 要素 | 役割 |
| --- | --- |
| `discord` モジュール | Discord に接続する唯一のプロセス。トークンはここだけが持つ |
| 機能モジュール | bot の処理。Discord の操作は `discord` に依頼する |
| `nekobus` | モジュール間通信(`Service` / `Ctx`) |
| `nekobus-state` | メモリ上の状態(`Var`)と TOML の設定(`Shared`) |
| `nekobus-db` | モジュール専用の DB 接続と、構造体で定義するテーブル |
| `nekocord` | Discord ライブラリ(`Bot`、`Discord::host`) |

## 2. レポジトリ構成

```text
bots/
├─ Cargo.toml            ワークスペース(members = crates/*)
├─ crates/
│  ├─ common/            モジュール間の約束(サービスの一覧、接続、型)
│  ├─ discord/           Discord に接続するプロセス
│  ├─ example/           機能モジュールの骨格(コピーして使う)
│  └─ <module>/          機能モジュール(1モジュール = 1クレート)
├─ config/<module>.toml  案: 人が編集する設定
├─ setup/db.surql        案: データベースと DB ユーザーの作成
├─ env/                  案: モジュールごとの環境変数(.gitignore に入れる)
└─ docs/SPEC.md          この文書
```

`crates/db` は廃止する。

### 依存の向き

```text
<module> ─→ common, nekocord, nekobus, nekobus-db, nekobus-state
discord  ─→ common, nekocord, nekobus
common   ─→ nekobus, serde, strum(Discord の型を渡すなら nekocord も)
```

- 機能モジュール同士は依存しない。呼び合うときは `common` の型を使って NATS を通す。
- `common` が持つ処理は、NATS につないで動かすこと(`Service::run`)と、見せる型の簡単なメソッドだけ。機能の処理は置かない。

## 3. 各プロジェクトの仕様

### 3.1 common

今の `nats.rs` は `nekobus` に置き換わったので削除する。空の `structs.rs` もなくし、モジュールごとのファイルにする。

```text
common/src/
├─ lib.rs
├─ service.rs      サービスの一覧(enum `Service`)と、つないで動かす `run`
├─ types.rs        持ち主のいない共通の型(必要になったら作る)
└─ <module>/       そのモジュールが他に見せる型
   ├─ mod.rs       中身を `pub use` で並べる
   ├─ rpc.rs       受け付ける操作(`Rpc`、`Job`)と、その返事
   └─ event.rs     出すイベント
```

使う側は `common::<module>::GetBalance` のように書く。小さいモジュールは `<module>.rs` 1つでもよい。

サービス名は enum、op 名と topic 名は送る型に結びつける。通信名は型名から決まるので、文字列は書かない(`GetCount` → `get_count`)。

```rust
#[derive(Clone, Copy, strum::IntoStaticStr)]
#[strum(serialize_all = "snake_case")]
pub enum Service { Discord, Example }

#[derive(Serialize, Deserialize, Rpc)]
#[rpc(Service::Example -> Count)] // 返事がなければ `-> ..` を省く
pub struct GetCount { pub user_id: u64 }

#[derive(Serialize, Deserialize, Job)]
#[job(Service::Example)]
pub struct ResetCount { pub user_id: u64 }

#[derive(Serialize, Deserialize, Event)]
#[event(Service::Example)] // topic は example.counted
pub struct Counted { pub user_id: u64, pub count: u32 }
```

| 種類 | 用途 | 相手が止まっているとき | 送る側 / 受ける側 |
| --- | --- | --- | --- |
| `Rpc` | 聞く、頼んで結果を見る | すぐエラー | `ctx.request` / `service.serve` |
| `Job` | 後ででも確実にやってもらう(2回届くことがある) | 起動後に届く | `ctx.submit` / `service.serve_job` |
| `Event` | 起きたことを、聞いている全員に知らせる | 届かない(`#[event(Service::X, durable)]` なら起動後に届く) | `ctx.publish` / `service.subscribe` |

決まり:

- 型は、受け付けるモジュール(イベントは出すモジュール)のフォルダに置く。2つ以上のモジュールが使い、持ち主を決められない型だけ `types.rs` に置く。
- 呼び出し元が原因で断ることは、返事の型に入れる(`#[rpc(Service::Bank -> Result<Account, Refusal>)]`)。`Refusal` には `#[derive(nekobus::Refusal)]` を付ける。断るときは、derive が作る小文字の関数を使う(`Err(Refusal::not_found(&req.id))`)。文章は持たせず、どう伝えるかは頼んだ側が決める。操作ごとに理由が違うなら、`pub mod withdraw { pub struct Withdraw; pub enum Refusal }` のように `mod` でまとめる。
- 受ける側は `Answer<Account, Refusal>` を返す(断らない操作は `anyhow::Result<Account>`)。断るときも内部の問題(DB の失敗など)も `Err`(`?`)で返す。断る理由は型付きで(`Ok(Err(refusal))`)、それ以外は `CallError::Internal(文章)` として届き、内部の問題は受けた側から管理者にも通知される。文章で処理を分けない。
- `CallError::Timeout` は、実行されたかどうか分からない。お金の操作などを自動でやり直さない。
- 送る型の名前を変えると通信名も変わる。使うモジュールをすべて更新する。未処理のジョブが残る場合などは、`#[job(Service::X, name = "..")]` で元の名前に固定する。
- `Service` の variant 名を変えると、通信名、DB 名、コマンドの先頭も変わる。
- 通信の形式は MessagePack。serde の型ならそのまま使え、`serde_json::Value` や `flatten` も送れる。
- 後から項目を足すときは `#[serde(default)]` を付ける(片方だけ先に更新しても読める)。
- `Member`、`Message`、`Role`、`MemberRef`、イベントなどの `nekocord` の型は、そのまま渡して受け取り側で操作できる。受け取る側も `Bot::new(service)` で bot を作っておく。`Cmd` と `Press` は渡せない。`Webhook` はトークンも一緒に渡る。
- DB の行の型は置かない。通信用の型とは分け、各モジュールの中に置く。

処理の置き場所:

| 処理 | 置き場所 |
| --- | --- |
| 型の中身だけで済むもの(`balance.can_borrow()` など) | `common/src/<module>/` に普通の `impl` |
| 呼ぶ側の手間を減らすもの(`Balance::get(&ctx, user)` など) | `common/src/<module>/` に普通の `impl` |
| DB などを使う、そのモジュール本来の処理 | `<module>/src` の行の型(`Account` など)に普通の `impl` |
| 行の型から見せる型への変換 | 見せる型に `#[derive(Shared)]`、行の型に `#[derive(Share)]` |

```rust
#[record]
#[derive(Debug, Clone, Default, Share)]
#[share(Balance, can_borrow = |a| a.can_borrow())] // 変換先と、計算して入れる項目
pub struct Account {
    #[key]
    pub user: u64,       // 同じ名前なら何も書かない
    #[share(amount)]
    pub balance: u64,    // 名前が違う
    pub memo: String,    // Balance にないので渡らない
}

service.serve(|_ctx, req: GetBalance| async move {
    Ok(ACCOUNTS.get(req.user).await?.unwrap_or_default().into())
});
```

見せる型の項目を埋められないとコンパイルエラーになる。同じ名前でも渡したくない項目には `#[share(skip)]` を付ける。

### 3.2 discord

Discord との接続だけを担当する。機能の処理は書かない。

| 項目 | 内容 |
| --- | --- |
| サービス名 | `discord`(2つ目の bot は `discord-sub`) |
| 構成 | `common::Service::Discord.run(..)` の中で `Discord::host(token)` を載せる |
| ファイル | `src/main.rs` だけ |
| 環境変数 | `TOKEN`、`REPORT_CHANNEL`(知らせを投稿するチャンネル ID)、`REPORT_USER`(メンションするユーザー ID) |
| DB | 使わない |
| 特権 Intent | 使う機能に合わせて `.intents(Intents::MESSAGE_CONTENT \| Intents::GUILD_MEMBERS)` のように足し、Developer Portal でも有効にする |

今の `lib.rs`、`discord.rs`、`nats.rs` と、`serenity`、`songbird` への直接の依存は削除する。
```rust
let id = |name: &str| -> anyhow::Result<u64> { Ok(std::env::var(name)?.parse()?) };
let reports = ReportTo::channel(id("REPORT_CHANNEL")?).user(id("REPORT_USER")?);
service.add(Discord::host(std::env::var("TOKEN")?).report_to(reports));
```

`report_to` を付けると、全モジュールの警告とエラーをこのチャンネルに投稿する(7章)。

音声を使うなら、`nekocord` の `voice` フィーチャーをこのクレートで有効にする。ビルドに libopus か cmake、YouTube などの再生に `yt-dlp` が必要。

### 3.3 機能モジュール(共通の形)

手本は `crates/example` と `common/src/example/`。`/example count` とボタンでカウンターを増やし、他のモジュールからは `get_count` で読める。

モジュール名は、次のすべてに同じものを使う。

**クレート名 = サービス名 = データベース名 = DB ユーザー名 = スラッシュコマンドの先頭(`/<モジュール名> <コマンド>`)**

サービス名は `common::Service` の variant から作り、コードでは `Service::Example.name()` で取り出す。

使える文字は、英小文字、数字、`_` とする(**案**。Discord と SurrealDB の両方でそのまま書ける形)。

```text
crates/<module>/
├─ Cargo.toml
└─ src/
   ├─ main.rs        起動と組み立てだけ
   ├─ commands.rs    コマンド、イベント、ボタンや選択メニュー
   ├─ serve.rs       他モジュールから呼ばれる処理
   ├─ db.rs          行の型とテーブル
   └─ config.rs      設定と、メモリ上の状態
```

ファイル分けは**案**。小さいモジュールは使わないファイルを作らなくてよい。

起動の順番(2以降は `Service::Example.run(async |service| { .. })` の中に書く。失敗すると管理者に知らせてから終了する):

1. 環境変数を読む
2. 設定ファイルを読む(誤りはここで止める)
3. `db::DB.connect(PROJECT, service.name())` で DB に接続する。テーブルの定義もここで適用される
4. `serve.rs` の処理を登録する
5. `let bot = Bot::new(service);` で bot を作り、コマンドやイベントを登録する

Discord に関する決まり:

- `nekocord` は `default-features = false` で使う(音声の実体は `discord` 側にある)。
- `bot` はコピーできる値なので、定期処理などには引数で渡す。処理の中では `cx.bot`、`press.bot`、`m.bot`(イベント)から取り出す。
- `choose!`、`collect!`、`confirm` の待ち受けは、再起動すると消える。再起動後も動かすボタンは `bot.component` を使う。
- `nekocord` は接続役のサービス名を `discord` とみなす。`common::Service::Discord` の variant 名を変えるなら、各モジュールで `Bot::new(service).hosted_by(Service::Discord.name())` とする。
- コマンドやボタンの処理から他のモジュールを呼ぶときは `cx.request(&型)`、イベントでは `m.bot.request(&型)` を使う(`submit`、`publish`、`notify` も同じ)。
- 使える人や場所は `.filter(..)`、`.include_*`、`.exclude_*` で絞る。コマンド、イベント、ボタン、待ち受けのどれでも同じ。
- `bot.component` の名前にはモジュール名を付けない(`nekocord` がサービス名を付ける)。
- `bot.component` では、押した人の権利と、今その操作をしてよいかを処理の中で確かめる。
- `discord` が止まっていても届けたい送信には `.queued()` を付ける(コマンドへの返信には使えない)。
- 同じモジュールは1プロセスだけ動かす。

## 4. 通信

### 使い分け

普段は 3.1 の型に結びつけた書き方を使う。中身は次の表の操作と同じ。

| 送る側 / 受ける側 | 宛先 | 相手が落ちていたら | 使う場面 |
| --- | --- | --- | --- |
| `call` / `handle` | 1つ | すぐエラー | 返事がほしい問い合わせや変更 |
| `send` / `handle_job` | 1つ | 起動後に届く | 必ず実行してほしい依頼 |
| `emit` / `on_event` | 全部 | 届かない | 取りこぼしてよい通知 |
| `emit_durable` / `on_durable_event` | 購読している全部 | 起動後に届く | 取りこぼせない通知 |

### 注意

- `nekobus` の `Service::nats` は直接呼ばず、`common::Service` の `run()` を使う。プロジェクト名はその中で指定している。
- NATS を別のマシンに置くなら、環境変数 `NEKOBUS_NATS_URL` で接続先を指定する(標準は `nats://127.0.0.1:4222`)。その場合は NATS の認証も必要になる。
- `call` の待ち時間は標準で10秒。`Timeout` は「実行されたか分からない」なので、そのまま再実行しない。
- `handle_job` と `on_durable_event` は、同じものが2回以上実行されることがある。2回実行しても結果が変わらないように作る。
- 失敗したジョブは5秒後に再配送し、10回で打ち切る。応答期限は60秒なので、それより長い処理は途中で再配送されうる。
- 保存されたジョブとイベントは7日で消える。
- `emit_durable` は、受ける側が一度も起動していないと、そのイベントは残らない。
- 1回の送信は、標準の設定で1MBまで。

## 5. データベース

SurrealDB をサーバーとして動かし、各モジュールが自分で直接接続する。

| SurrealDB の階層 | 対応するもの |
| --- | --- |
| Namespace | プロジェクト全体(`common::PROJECT` = `bots`) |
| Database | モジュール |
| Table | そのモジュールが自由に決める |

決まり:

- DB ユーザーはモジュールごとに、そのデータベース専用で作る(`DEFINE USER ... ON DATABASE`、ロールは `EDITOR`)。
- 他のモジュールのデータは、読み書きとも NATS で管轄モジュールに依頼する。
- 他のモジュールのデータをまとめて変えるときは、`ctx.transaction([Service::Bank, Service::Shop], async |tx| { tx.request(&..).await?; .. })` を使う。使わせる操作は、持ち主のモジュールが `service.serve_tx(&DB, withdraw)` で登録する。処理は `async fn withdraw(tx: &Tx, req: Withdraw) -> Answer<Account, Refusal>` と書き、DB の型のまま返す(`serve_tx` が `common` の型に変換する)。
  - 起こり得る失敗を `#[derive(TxError)] enum BuyError { Withdraw(withdraw::Refusal), Give(give_item::Refusal), Internal(anyhow::Error) }` のように並べ、`Result<(), BuyError>` で受けて `match` で分ける。断る理由が1種類なら `Answer<T, Refusal>` で受ける。
  - 1つでも失敗するか断られると、全部取り消される。中で返信などをしない(やり直すことがある)。
  - 2つ以上のモジュールを使う間は、そのモジュールへの他の書き込みが待つので、短く済ませる。
  - 確定の途中で誰かが落ちても、起動後に自動で続きが反映される。その間に断られる状況になった場合だけ、管理者に通知が来るので手で直す。
- `DB.transaction` と `serve_tx` の中では、断るときも `Err` で抜ける。`Err` なら全部取り消される。
- 同時に更新されうる処理(状態を次に進めるなど)は、1行なら `update` か `upsert`、複数の行なら `DB.transaction` を使う。競合したときの読み直しは `nekobus-db` が行う。やり直すと中の処理も再び動くので、送信などを入れない。

### テーブルとユーザーの作り方

| 対象 | 作り方 |
| --- | --- |
| テーブル定義 | `db.rs` の構造体から作り、起動時に適用する |
| Namespace、Database、DB ユーザー | root で `setup/db.surql` を手動で流す |

```rust
#[record]
#[derive(Debug, Clone, Default)]
pub struct Counter {
    #[key]
    pub user: u64,
    pub count: u32,
}

pub static DB: Database = Database::new().table::<Counter>();
pub static COUNTERS: Table<Counter> = Table::new(&DB);

let now = COUNTERS.upsert(user, |c| c.count += 1).await?.count;
let top = COUNTERS.all().order_desc(Counter::COUNT).limit(10).await?;
```

使える操作と列の指定は `nekobus` の README にある。

- 列を足すときは、`Option` にするか `#[default(..)]` を付ける。
- 構造体から消した列は、データを残したまま警告が出る。警告にある SQL を手動で実行して消す。
- 型を変えて、今あるデータが合わなければ、起動時にエラーで止まる。`#[convert(..)]` で変換方法を決める。

### 接続の設定

`DB.connect` は、次の環境変数を読む。

| 環境変数 | 標準値 | bots での指定 |
| --- | --- | --- |
| `NEKOBUS_DB_URL` | `ws://127.0.0.1:8000` | 標準のまま |
| `NEKOBUS_DB_PASSWORD` | なし(必須) | モジュールごとに別の値 |

パスワードの変数名はどのモジュールでも同じなので、1つの `.env` を全体で共有すると、値を分けられない。
`env/<module>.env` のように分けて、プロセスごとに読み込ませる(**案**)。

## 6. 設定と状態

| 種類 | 置き場所 |
| --- | --- |
| 秘密の値(トークン、パスワード) | 環境変数 |
| 人が編集する設定(チャンネル ID など) | TOML(`Shared`)。1つのファイルに書くプロセスは1つ |
| 再起動で消えてよい状態 | `Var` |
| 残す必要があるデータ | SurrealDB |

## 7. 起動と運用

- NATS は JetStream を有効にする: `nats-server -a 127.0.0.1 -js -sd ./nats-data`
- SurrealDB は `127.0.0.1` で待ち受け、データをディスクに保存する。
- NATS に接続できると bot を操作できるので、外部には公開しない。
- NATS と SurrealDB を先に起動する。モジュール同士はどの順でもよい(`discord` が後から起動すると、コマンドは登録し直される)。

### 管理者への知らせ

警告、エラー、パニック、終了した理由は、`discord` が `REPORT_CHANNEL` にメンション付きで投稿する。各モジュールでの設定は要らない。

- 自分で出すときは `tracing::warn!("..")` か `tracing::error!("..")`。問題ではないことを伝えるなら `ctx.notify("..")`。`eprintln!` は届かない。
- コマンドやイベントの処理が返した `Err` も届く。
- 同じ内容は10分に1回、1モジュールで1分に10件まで。省いた件数は後で届く。
- `discord` が止まっている間の分は、起動後に届く。
- 届かないもの: NATS が止まっている間の分、NATS につながる前の失敗、強制終了(電源断や `kill -9`)。

## 8. 今のコードからの移行手順

1. `crates/db` を削除する
2. `Cargo.toml` の依存を入れ替える
   - 削除: `async-nats`、`bytes`、`futures`、`postcard`、`serenity`、`songbird`
   - 追加: `nekobus`、`nekobus-state`、`nekobus-db`、`nekocord`(いずれも git 依存)
   - `nekobus` の git の指定は、`nekocord` 内の指定と同じ形にする(違うと別のクレート扱いになる)
   - `[workspace.package]` の `name` は Cargo が使わないキーなので消す
3. `common` を 3.1 の形にする(古い `nats.rs` は postcard なので、今の `nekobus` とは通信できない)
4. `discord` を 3.2 の形にする
5. `nekocord` の `VERIFY.md` に沿って、本物の Discord で確認する(まだ未確認)
6. 最初の機能モジュールを 3.3 の形で作る

## 9. 未決定のこと

### 作る機能モジュール

次は過去のレポジトリから挙げた**候補**で、作るかどうかは決まっていない。

| 候補 | 元 | 先に考えること |
| --- | --- | --- |
| 人狼 | `jinnrou` | `bot.component` と DB のトランザクションで足りる見込み |
| 読み上げ | `tts-bot`、`Velodicord` | WAV は約20秒(24kHz・16bit・モノラルの場合)で1MBを超える。`play_bytes` ではなく、ファイルに書いて `play_file` にする |
| Minecraft 連携 | `Velodicord` | Java 側から `nekobus` の形式(MessagePack と subject の名前、返信の包み方)に合わせるか、橋渡し役を置くか |
| サーバー間の中継 | `bridge-bot` | 音声の中継は、`nekocord` が音声の受信を扱わないので、今のままではできない |
| VC の自動作成 | `auto-voicechat-maker` | 特になし |

### その他

- 「**案**」と付けた、命名の文字、ファイル分け、`setup/` と `env/` の置き方
- 本番での起動方法(systemd など)
- 強制終了や NATS の停止を知らせる方法(外から見張る必要がある)
