use bevy::{prelude::*, window::PrimaryWindow};
use gem_titans::{
    board::{Board, Cell, Kind},
    movement::Drag,
    resolution::{Generator, resolve},
};

#[derive(Resource)]
struct Game(Board, Generator);

#[derive(Resource, Default)]
struct Selection(Option<Cell>);

#[derive(Component)]
struct TileVisual(Cell);

#[derive(Resource, Default)]
struct Movement {
    drag: Option<Drag>,
    turns: u32,
    last_waves: usize,
    last_combos: usize,
}

#[derive(Component)]
struct TimerText;

const DRAG_MS: u64 = 5000;

const BOARD_CENTER: Vec2 = Vec2::new(25., 15.);
const BOARD_EXTENT: f32 = 448.;

pub fn install(app: &mut App) {
    app.insert_resource(Game(
        Board::new(8, 8).expect("valid board size"),
        Generator::new(42, 64),
    ))
    .init_resource::<Selection>()
    .init_resource::<Movement>()
    .add_systems(Startup, setup)
    .add_systems(Update, (drag_input, render, timer_text).chain());
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    label(&mut commands, "GEM TITANS", -340., 268., 28.);
    commands.spawn((
        TimerText,
        Text2d::new("5.0s"),
        TextFont {
            font_size: 22.,
            ..default()
        },
        TextColor(Color::srgb(0.50, 0.85, 0.70)),
        Transform::from_xyz(25., 268., 5.),
    ));
    label(&mut commands, "COLOSSUS", 350., 235., 19.);
    label(&mut commands, "RELICS", 350., 140., 18.);
    label(&mut commands, "CONSUMABLES", 25., -250., 15.);
}

fn label(commands: &mut Commands, text: &str, x: f32, y: f32, size: f32) {
    commands.spawn((
        Text2d::new(text),
        TextFont {
            font_size: size,
            ..default()
        },
        TextColor(Color::srgb(0.95, 0.81, 0.55)),
        Transform::from_xyz(x, y, 5.),
    ));
}

fn cell_size(board: &Board) -> f32 {
    BOARD_EXTENT / board.width().max(board.height()) as f32
}

fn cell_position(board: &Board, cell: Cell) -> Vec2 {
    let size = cell_size(board);
    BOARD_CENTER
        + Vec2::new(
            (cell.x as f32 + 0.5 - board.width() as f32 / 2.) * size,
            (board.height() as f32 / 2. - cell.y as f32 - 0.5) * size,
        )
}

fn cell_at(board: &Board, position: Vec2) -> Option<Cell> {
    let size = cell_size(board);
    let x = ((position.x - BOARD_CENTER.x) / size + board.width() as f32 / 2.).floor();
    let y = ((BOARD_CENTER.y - position.y) / size + board.height() as f32 / 2.).floor();
    if x < 0. || y < 0. || x >= board.width() as f32 || y >= board.height() as f32 {
        return None;
    }
    Some(Cell {
        x: x as usize,
        y: y as usize,
    })
}

fn drag_input(
    mouse: Res<ButtonInput<MouseButton>>,
    time: Res<Time<Real>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    mut game: ResMut<Game>,
    mut selection: ResMut<Selection>,
    mut movement: ResMut<Movement>,
) {
    let (Ok(window), Ok((camera, transform))) = (windows.single(), cameras.single()) else {
        return;
    };
    let now = time.elapsed().as_millis() as u64;
    let target = window
        .cursor_position()
        .and_then(|p| camera.viewport_to_world_2d(transform, p).ok())
        .and_then(|p| cell_at(&game.0, p));
    if mouse.just_pressed(MouseButton::Left) && window.focused {
        movement.drag = target.and_then(|cell| Drag::begin(&game.0, cell, DRAG_MS));
        selection.0 = movement.drag.as_ref().map(Drag::held);
    }
    let Some(drag) = movement.drag.as_mut() else {
        return;
    };
    if window.focused && !drag.expired(now) && mouse.pressed(MouseButton::Left) {
        if let Some(cell) = target
            && cell != drag.held()
        {
            drag.move_to(&mut game.0, cell, now);
            selection.0 = Some(drag.held());
        }
    } else {
        let committed = drag.swaps() > 0;
        movement.drag = None;
        if committed {
            movement.turns += 1;
            let Game(board, generator) = &mut *game;
            let outcome = resolve(board, 100, |gems| generator.refill(gems));
            movement.last_waves = outcome.waves.len();
            movement.last_combos = outcome.waves.iter().map(|w| w.formations.len()).sum();
            if outcome.capped {
                // M4 replaces this temporary recovery with finite-pool repair.
                *board = Board::new(8, 8).expect("valid board size");
            }
        }
        selection.0 = None;
    }
}

fn timer_text(
    time: Res<Time<Real>>,
    movement: Res<Movement>,
    mut labels: Query<&mut Text2d, With<TimerText>>,
) {
    let now = time.elapsed().as_millis() as u64;
    let remaining = movement
        .drag
        .as_ref()
        .map_or(DRAG_MS, |drag| drag.remaining_ms(now));
    for mut label in &mut labels {
        let value = format!(
            "{:.1}s | Turns: {} | Chains: {} | Combos: {}",
            remaining as f32 / 1000.,
            movement.turns,
            movement.last_waves,
            movement.last_combos,
        );
        if label.0 != value {
            label.0 = value;
        }
    }
}

fn palette(kind: Kind) -> ([f32; 3], &'static [&'static str; 7]) {
    match kind {
        Kind::Ruby => (
            [0.86, 0.24, 0.40],
            &[
                "..###..", ".#+++#.", "#++ooo#", "#+oooo#", "#ooooo#", ".#ooo#.", "..###..",
            ],
        ),
        Kind::Sapphire => (
            [0.28, 0.52, 0.89],
            &[
                ".#####.", "#+++oo#", "#++ooo#", "#ooooo#", "#ooooo#", "#ooooo#", ".#####.",
            ],
        ),
        Kind::Emerald => (
            [0.23, 0.74, 0.48],
            &[
                "..###..", ".#+++#.", "#+oooo#", "#ooooo#", "#ooooo#", ".#ooo#.", "..###..",
            ],
        ),
        Kind::Amethyst => (
            [0.64, 0.39, 0.89],
            &[
                "...#...", "..#+#..", "..#o#..", ".#+oo#.", ".#ooo#.", "#ooooo#", "#######",
            ],
        ),
        Kind::Topaz => (
            [0.95, 0.77, 0.26],
            &[
                "...#...", "..#+#..", ".#++o#.", "#+oooo#", ".#ooo#.", "..#o#..", "...#...",
            ],
        ),
        Kind::Amber => (
            [0.93, 0.49, 0.22],
            &[
                "..###..", ".#+++#.", ".#ooo#.", "#ooooo#", "#ooooo#", ".#ooo#.", "..###..",
            ],
        ),
    }
}

fn render(
    mut commands: Commands,
    game: Res<Game>,
    selection: Res<Selection>,
    visuals: Query<(Entity, &TileVisual)>,
    mut previous: Local<Option<(Board, Option<Cell>)>>,
) {
    if !game.is_changed() && !selection.is_changed() {
        return;
    }
    let board = &game.0;
    let size = cell_size(board);
    for (i, gem) in board.gems().iter().enumerate() {
        let cell = Cell {
            x: i % board.width(),
            y: i / board.width(),
        };
        if previous.as_ref().is_some_and(|(old, selected)| {
            old.gem(cell) == Some(*gem) && (*selected == Some(cell)) == (selection.0 == Some(cell))
        }) {
            continue;
        }
        for (entity, visual) in &visuals {
            if visual.0 == cell {
                commands.entity(entity).despawn();
            }
        }
        let p = cell_position(board, cell);
        let tile_color = if selection.0 == Some(cell) {
            Color::srgb(0.51, 0.39, 0.60)
        } else if (cell.x + cell.y).is_multiple_of(2) {
            Color::srgb(0.17, 0.13, 0.24)
        } else {
            Color::srgb(0.13, 0.10, 0.19)
        };
        commands.spawn((
            TileVisual(cell),
            Sprite::from_color(tile_color, Vec2::splat(size - 2.)),
            Transform::from_xyz(p.x, p.y, 0.),
        ));
        let (rgb, pattern) = palette(gem.kind);
        let pixel = (size * 0.72 / 7.).floor();
        for (y, row) in pattern.iter().enumerate() {
            for (x, ch) in row.bytes().enumerate() {
                let color = match ch {
                    b'#' => Color::srgb(rgb[0] * 0.48, rgb[1] * 0.48, rgb[2] * 0.48),
                    b'+' => Color::srgb(
                        rgb[0] * 0.45 + 0.55,
                        rgb[1] * 0.45 + 0.55,
                        rgb[2] * 0.45 + 0.55,
                    ),
                    b'o' => Color::srgb(rgb[0], rgb[1], rgb[2]),
                    _ => continue,
                };
                commands.spawn((
                    TileVisual(cell),
                    Sprite::from_color(color, Vec2::splat(pixel)),
                    Transform::from_xyz(
                        p.x + (x as f32 - 3.) * pixel,
                        p.y + (3. - y as f32) * pixel,
                        1.,
                    ),
                ));
            }
        }
    }
    *previous = Some((board.clone(), selection.0));
}
