# Clione Engine

This is a Game Engine for CLI Games. It is based on ECS (Entity Component System) and written in Rust.

## Features

- Data-driven design
- Modular design
- lightweight and fast, suitable for CLI games
- Character-based rendering system
- Terminal input and output support
- Cross-platform support (Windows, Linux, macOS, Android(Linux))
- Free and open-source (MIT OR Apache-2.0)

### Data Driven

Based on ECS(Entity Component System) architecture.<br>

- **High performance**: CPU Cache friendly, parallel processing, and low overhead.
- **Low coupling**: Components are independent of each other, making it easy to add or remove components without affecting other parts of the system.

```rust
struct Player;

fn system(ctx: &mut SystemContext) {
    let player_query = ctx.query::<&Player>();
    for (player_entity, player) in player_query.iter() {
    }
}
```

### Modular Design

Modular design makes it easy to add or remove features without affecting other parts of the system.

```rust
struct MyPlugin;

impl Plugin for MyPlugin {
    fn build(&self, app: &mut App) {
        app.add_system(ScheduleStage::Update, my_system);
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MyPlugin);
}
```

### Character-based Rendering System

- **Sprite Rendering**: Render sprites with different layers and priorities.
- **Camera System**: Support for multiple cameras with different viewports and layers.
- **Ascii Art Rendering**: Render ASCII art with different colors and styles.
- **Optimal Rendering**: 
  - Differential rendering system that only updates the parts of the screen that have changed, reducing flickering and improving performance.
  - Reduses control sequences and escape codes to a minimum, improving performance and reducing flickering.
- **Customizable Rendering**: Support for custom rendering systems, allowing developers to implement their own rendering logic.

![](https://raw.githubusercontent.com/kazanefu/clione/main/docs/images/rendering_image.png)

### Terminal Input and Output Support

### Collision Detection

`DefaultPlugin` includes collision detection, using a single thread by default. Enable the
`parallel` feature to use parallel narrow-phase checks:

```toml
clione = { version = "0.1.14", features = ["parallel"] }
```

### Cross-platform Support

Support for Windows, Linux, macOS, and Android(Linux).
