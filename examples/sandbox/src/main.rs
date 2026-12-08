use clione::clione_render::Camera;
use clione::prelude::*;

const VIEW_SIZE: Size = Size::new(80, 24);

struct Player;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugin {
        output_frame_size: VIEW_SIZE,
    });

    app.world_mut()
        .resource_mut::<InputSettings>()
        .expect("InputSettings should be installed by DefaultPlugin")
        .set_mode(InputMode::Raw);

    let player_image = colored_image(
        "@",
        Color::Rgb {
            r: 255,
            g: 190,
            b: 40,
        },
    );
    let instructions_image = colored_image(
        "WASD: move    Q: quit",
        Color::Rgb {
            r: 90,
            g: 210,
            b: 255,
        },
    );

    let (player_image, instructions_image) = {
        let assets = app
            .world_mut()
            .resource_mut::<Assets<&'static str, ImageSource>>()
            .expect("DefaultRenderPlugin should install image assets");
        assets.insert("sandbox-player", ImageSource::Single(player_image));
        assets.insert(
            "sandbox-instructions",
            ImageSource::Single(instructions_image),
        );
        let player_image = assets
            .get(&"sandbox-player")
            .expect("player image was just inserted");
        let instructions_image = assets
            .get(&"sandbox-instructions")
            .expect("instructions image was just inserted");
        (player_image, instructions_image)
    };

    let world = app.world_mut();
    let camera = world.spawn();
    world.insert(
        camera,
        Camera {
            target_rect: Rect::new(Vec2i::new(0, 0), VIEW_SIZE),
            ..Default::default()
        },
    );
    world.insert(camera, Transform::from_translation(Vec2::new(0.0, 0.0)));

    let player = world.spawn();
    world.insert(player, Player);
    world.insert(
        player,
        Sprite::from_image(player_image).with_center(Vec2::new(0.0, 0.0)),
    );
    world.insert(player, Transform::from_translation(Vec2::new(40.0, 12.0)));

    let instructions = world.spawn();
    world.insert(
        instructions,
        Sprite::from_image(instructions_image).with_center(Vec2::new(0.0, 0.0)),
    );
    world.insert(
        instructions,
        Transform::from_translation(Vec2::new(2.0, 0.0)),
    );

    app.add_systems(ScheduleStage::Update, move_player);
    app.run();
}

fn colored_image(text: &str, foreground: Color) -> Image {
    let mut image = Image::from_raw_text(text);
    for cell in &mut image.cells {
        if let Some(glyph) = cell.glyph {
            *cell = Cell::new(glyph).foreground(foreground);
        }
    }
    image
}

fn move_player(context: &mut SystemContext) {
    let Some(input) = context.resource::<KeyboardInput>() else {
        return;
    };
    let should_quit = input.quit_requested()
        || input.just_pressed(Key::Char('q'))
        || input.just_pressed(Key::Char('Q'));
    let dx = i32::from(input.just_pressed(Key::Char('d')) || input.just_pressed(Key::Char('D')))
        - i32::from(input.just_pressed(Key::Char('a')) || input.just_pressed(Key::Char('A')));
    let dy = i32::from(input.just_pressed(Key::Char('s')) || input.just_pressed(Key::Char('S')))
        - i32::from(input.just_pressed(Key::Char('w')) || input.just_pressed(Key::Char('W')));

    if should_quit {
        if let Some(exit) = context.resource_mut::<AppExit>() {
            exit.request();
        }
        return;
    }

    if dx == 0 && dy == 0 {
        return;
    }

    let mut players = context.query_mut::<(&Player, &mut Transform)>();
    for (_, (_, transform)) in players.iter_mut() {
        transform.translation.x =
            (transform.translation.x + dx as f32).clamp(0.0, VIEW_SIZE.width as f32 - 1.0);
        transform.translation.y =
            (transform.translation.y + dy as f32).clamp(1.0, VIEW_SIZE.height as f32 - 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app_with_player() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(clione::clione_core::CorePlugins)
            .add_plugins(clione::DefaultRenderPlugin {
                output_frame_size: VIEW_SIZE,
            })
            .add_plugins(InputPlugin);

        let player_image = {
            let assets = app
                .world_mut()
                .resource_mut::<Assets<&'static str, ImageSource>>()
                .unwrap();
            assets.insert(
                "test-player",
                ImageSource::Single(Image::from_raw_text("@")),
            );
            assets.get(&"test-player").unwrap()
        };

        let world = app.world_mut();
        let camera = world.spawn();
        world.insert(
            camera,
            Camera {
                target_rect: Rect::new(Vec2i::new(0, 0), VIEW_SIZE),
                ..Default::default()
            },
        );
        world.insert(camera, Transform::default());

        let player = world.spawn();
        world.insert(player, Player);
        world.insert(player, Sprite::from_image(player_image));
        world.insert(player, Transform::from_translation(Vec2::new(4.0, 4.0)));

        app.add_param_system(ScheduleStage::Update, move_player);
        (app, player)
    }

    fn key_press(key: char) -> InputEvent {
        InputEvent::Keyboard(KeyboardEvent {
            key: Key::Char(key),
            key_code: None,
            modifiers: KeyboardModifiers::default(),
            state: ButtonState::Pressed,
        })
    }

    #[test]
    fn moves_for_each_raw_key_press() {
        let (mut app, player) = app_with_player();

        app.world_mut().send_message(key_press('w'));
        app.update();
        app.world_mut().send_message(key_press('w'));
        app.update();

        let transform = app.world().get::<Transform>(player).unwrap();
        assert_eq!(transform.translation.y, 2.0);
    }

    #[test]
    fn quits_on_q_key_press() {
        let (mut app, _) = app_with_player();
        app.world_mut().send_message(key_press('q'));

        app.update();

        assert!(app.world().resource::<AppExit>().unwrap().is_requested());
    }

    #[test]
    fn movement_reaches_the_rendered_frame() {
        let (mut app, _) = app_with_player();
        app.world_mut().send_message(key_press('w'));

        app.update();
        app.update();

        let frame = &app.world().resource::<OutputFrame>().unwrap().frame;
        assert_eq!(frame.get(Vec2i::new(4, 3)).unwrap().glyph, Some('@'));
        assert_eq!(frame.get(Vec2i::new(4, 4)).unwrap().glyph, None);
    }
}
