# Clione 利用ガイド

Clione は、端末上で動作するゲームを ECS で構築するための Rust ライブラリです。
ゲームの状態は `World` の Entity、Component、Resource、Message として管理し、
`App` が Schedule を毎 tick 実行します。

## 依存関係と Prelude

ゲーム側では facade crate を依存関係に追加し、通常は次の import を使用します。

```rust
use clione::prelude::*;
```

低レベルの ECS だけを使う場合は `clione_core` を直接利用できます。`Camera` は
`clione::clione_render::Camera`、衝突判定の型は `clione::clione_collision` から import します。

`app` を使う以降のコード片は、`let mut app = App::new();` の後に書くものとします。

## App とゲームループ

```rust
use clione::prelude::*;

fn main() {
    let mut app = App::new();
    app.add_systems(ScheduleStage::Startup, |world: &mut World| {
        world.insert_resource(0_u32);
    });
    app.add_systems(ScheduleStage::Update, |world: &mut World| {
        *world.resource_mut::<u32>().unwrap() += 1;
    });

    // テストや外部ループでは1 tickだけ実行する。
    app.update_with_delta(std::time::Duration::from_millis(16));
    // 実際のゲームでは終了要求まで app.run() を実行する。
}
```

`update()` は実時間の差分を使い、`update_with_delta()` は決定的なテストに使います。
`App::run()` は tick を繰り返し、`AppExit` リソースの `request()` が呼ばれると終了します。
1 tick は次の順に実行されます。

1. 予約済みの Commands を適用し、時刻を進める
2. `Startup`（最初の tick のみ）
3. State 遷移の `OnExit`、`OnEnter`
4. `FixedUpdate`（経過時間に応じて0回以上）
5. `PreInput` から `Render` までの Schedule
6. `OnMessage` の System
7. 古い Message と変更フラグの破棄

## Plugin

機能単位の初期化は `Plugin` にまとめます。

```rust
struct ScorePlugin;

impl Plugin for ScorePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(0_u32);
        app.add_systems(ScheduleStage::Update, |world: &mut World| {
            *world.resource_mut::<u32>().unwrap() += 1;
        });
    }
}
```

## Entity と Component

Component は `Send + Sync + 'static` の値として Entity に追加します。

```rust
#[derive(Debug, PartialEq)]
struct Position { x: i32, y: i32 }

let entity = app.world_mut().spawn();
app.world_mut().insert(entity, Position { x: 1, y: 2 });
assert_eq!(app.world().get::<Position>(entity).unwrap().x, 1);
```

`despawn`、`remove::<T>`、`is_alive` も `World` から利用できます。削除された Entity
の番号が再利用されても世代番号が変わるため、古い Entity は有効になりません。

## Query

読み取り Query と可変 Query を使って Component を走査します。

```rust
app.add_param_system(ScheduleStage::Update, |context: &mut SystemContext| {
    let mut positions = context.query_mut::<&mut Position>();
    for (_entity, position) in positions.iter_mut() {
        position.x += 1;
    }
});
```

複数 Component は tuple で指定できます。

```rust
let mut query = context.query_mut::<(&mut Position, &Velocity)>();
for (_entity, (position, velocity)) in query.iter_mut() {
    position.x += velocity.x;
}
```

同一システムで複数の Query や Resource を取得する場合は `SystemContext` を使います。
同じ Component / Resource に対する読み書き競合は、パラメータ取得時に検出され、panic します。
`query_mut` は、読み取りだけの Component も含めて、指定した型すべてを排他的に扱います。

### Added / Changed フィルタ

`Added<T>` は現在の変更世代で Component が追加された Entity、
`Changed<T>` は Component が追加または変更された Entity を選択します。

```rust
app.add_param_system(ScheduleStage::Update, |context: &mut SystemContext| {
    let query = context.query::<(&Position, Added<Position>)>();
    for (entity, (position, _)) in query.iter() {
        println!("{entity:?}: {} {}", position.x, position.y);
    }
});
```

Component の変更世代は Entity と Component 型ごとに管理され、tick の終了時に
変更フラグがリセットされます。そのため、同じ tick で変更より先に実行された System からは
その変更が見えません。`World::component_change_generation::<T>(entity)`で、この tick の
最後の変更の世代番号も確認できます。

`With<T>` と `Without<T>` はComponentの存在だけを条件にするフィルタです。

```rust
let query = context.query::<(&Position, With<Player>)>();
let query = context.query::<(&Position, Without<Hidden>)>();
```

## Resource

Resource は World に型ごとに一つだけ存在する共有データです。

```rust
app.insert_resource(Time::default());
app.add_param_system(ScheduleStage::Update, |context: &mut SystemContext| {
    if let Some(time) = context.resource::<Time>() {
        let delta = time.delta();
        let _ = delta;
    }
});
```

`resource::<T>()` は読み取り、`resource_mut::<T>()` は可変アクセスです。

構造変更をエラーとして扱いたい場合は `try_insert`、`try_remove`、`try_despawn` を
使います。これらは `WorldError::InvalidEntity` と
`WorldError::MissingComponent` を返します。既存のbool / Option APIも互換性のため
利用できます。

## Commands と遅延変更

System 実行中の構造変更は `Commands` に積み、System 終了後に適用します。

```rust
app.add_param_system(ScheduleStage::Update, |context: &mut SystemContext| {
    let entity = context.spawn();
    context.commands().insert(entity, Position { x: 0, y: 0 });
});
```

`insert`、`remove`、`despawn`、予約 Entity の生成が利用できます。Commands の変更は
後続 System から見えるよう、各 System の後に flush されます。

## Messages

`Messages<T>` はデータ付きメッセージのキューです。`Events<T>` は互換用の
旧名称です。

```rust
#[derive(Debug)]
struct Damage(u32);

app.add_param_system(ScheduleStage::Update, |context: &mut SystemContext| {
    let mut writer = context.message_writer::<Damage>();
    writer.write(Damage(1));
});

app.add_param_system(ScheduleStage::Update, |context: &mut SystemContext| {
    if let Some(mut reader) = context.message_reader::<Damage>() {
        for damage in reader.read() {
            let _amount = damage.0;
        }
    }
});
```

Reader の既読位置は System ID とメッセージ型ごとに独立して保持されます。
`read()` は未読メッセージを返す iterator です。メッセージは、書き込んだ次の tick の終わりまで
保持されます。`OnMessage::<T>::new()`（または `OnEvent::<T>::new()`）を登録すると、
メッセージが保持されている tick だけ System を実行できます。1つのメッセージにつき最大2 tick
実行されるので、重複して処理しないように Reader で読み取ってください。

## State とライフサイクル

```rust
#[derive(Clone, PartialEq)]
enum GameState { Menu, Playing }

let mut app = App::new();
init_state(&mut app, GameState::Menu);
app.add_systems(OnEnter(GameState::Playing), |world: &mut World| {
    let _ = world.spawn();
});
app.add_systems(OnExit(GameState::Playing), |_world: &mut World| {});
```

State は `context.resource_mut::<State<GameState>>().unwrap().set(GameState::Playing)` のように
変更します。変更は遷移として記録され、対応する `OnExit`、`OnEnter` が次の tick の最初に
実行されます。初期値の `OnEnter` も最初の tick で実行されます。

## 実行順序と FixedUpdate

`ScheduleStage` には Startup、FixedUpdate、PreInput、Input、PreUpdate、Update、PostUpdate、
RenderPrepare、Render があり、この順に実行されます。同じ Stage の System は登録順に
実行されます。`add_system`（`&mut World` を受け取る System 用）と `add_param_system`
（`&mut SystemContext` 用）は `SystemId` を返し、依存関係を明示できます。

```rust
let input = app.add_system(ScheduleStage::Input, input_system).unwrap();
let update = app.add_system(ScheduleStage::Update, update_system).unwrap();
app.add_dependency(input, update).unwrap();
```

プラグインをまたぐ順序は、プラグイン内の個々の System 関数に依存せず、公開された
`SystemSet` の型で指定します。

```rust
struct GameplaySet;
impl SystemSet for GameplaySet {}

app.add_set_dependency(InputProcessingSet, GameplaySet).unwrap();
app.add_systems_in_set(ScheduleStage::Update, GameplaySet, update_system)
    .unwrap();
```

`InputProcessingSet` は `clione_input` と `clione` の prelude から利用できます。Set は順序付けの
ための目印で、System の実行される Stage は変わりません。Set の依存関係を指定すると、
一方の Set の全 System が、もう一方の Set の全 System より先に実行されます。

`FixedTime` の蓄積時間が step を超えた回数だけ FixedUpdate が実行されます。
`Time`、`VirtualTime`、`FixedTime` はゲーム速度、一時停止、固定刻みの制御に使います。

`FixedUpdate`の処理が重いときは、`FixedTime::set_max_steps`で1 tickあたりの回数に上限を付けると、
ゲームが止まる代わりにシミュレーションが遅くなります。

`App::run`の速度は`FrameRateLimit` Resourceで制限できます。`DefaultPlugin`は60 FPSに設定します。

## 直接 World / Schedule を使う

App が不要なライブラリやテストでは、World と Schedule を直接組み合わせられます。

```rust
let mut world = World::new();
let mut schedule = Schedule::new();
schedule
    .add_system(ScheduleStage::Update, |_world: &mut World| {})
    .unwrap();
schedule.run(&mut world);
```

## テストと注意点

ゲームロジックは端末 I/O から分離し、`World` と `update_with_delta()` を使うと
決定的にテストできます。端末入力、描画、raw mode、alternate screen は `clione_input`、
`clione_render`、`clione_terminal` の責務であり、core は端末へ直接アクセスしません。

`SystemContext` 内部では複数の参照を安全に共存させるためアクセスを記録しています。
同一型への可変アクセスを複数取得する設計は避け、必要なら一つの Query にまとめてください。

## Core標準型

端末非依存の座標・描画・入力型はcoreから利用できます。

```rust
let mut frame = Frame::new(Size::new(80, 24));
frame.set(Vec2i::new(2, 1), Cell::new('@'));
let event = InputEvent::Text("q".to_owned());
let _ = (event, TerminalSize(Size::new(80, 24)), Layer(1));
```

`Frame::set`は範囲外なら`false`を返し、`Frame::get`は範囲外なら`None`を返します。
端末I/OやANSI変換はcoreでは行わず、`clione_terminal`が担当します。

## 各機能のドキュメント

- [入力](../crates/clione_input/README.md)
- [描画](../crates/clione_render/README.md)
- [端末入出力](../crates/clione_terminal/README.md)
- [衝突判定](../crates/clione_collision/README.md)
- [画像ファイル](../crates/clione_image/README.md)
- [音声](../crates/clione_audio/README.md)
- [ピクセル物理](../crates/clione_pxphysics/README.md)
