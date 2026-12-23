use bevy::{prelude::*, window::PrimaryWindow};
use gem_titans::board::{Board, Cell, Kind};

#[derive(Resource)]
struct Game(Board);

#[derive(Resource, Default)]
struct Selection(Option<Cell>);

#[derive(Component)]
struct TileVisual;

const BOARD_CENTER: Vec2 = Vec2::new(25., 15.);
const BOARD_EXTENT: f32 = 448.;

pub fn install(app: &mut App) {
    app.insert_resource(Game(Board::new(8, 8).expect("valid board size")))
        .init_resource::<Selection>()
        .add_systems(Startup, setup)
        .add_systems(Update, (select, render).chain());
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    label(&mut commands, "GEM TITANS", -340., 268., 28.);
    label(&mut commands, "BOARD TEST", 25., 268., 20.);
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

fn select(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    game: Res<Game>,
    mut selection: ResMut<Selection>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let (Ok(window), Ok((camera, transform))) = (windows.single(), cameras.single()) else {
        return;
    };
    selection.0 = window
        .cursor_position()
        .and_then(|p| camera.viewport_to_world_2d(transform, p).ok())
        .and_then(|p| cell_at(&game.0, p));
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
    visuals: Query<Entity, With<TileVisual>>,
) {
    if !game.is_changed() && !selection.is_changed() {
        return;
    }
    for entity in &visuals {
        commands.entity(entity).despawn();
    }
    let board = &game.0;
    let size = cell_size(board);
    for (i, gem) in board.gems().iter().enumerate() {
        let cell = Cell {
            x: i % board.width(),
            y: i / board.width(),
        };
        let p = cell_position(board, cell);
        let tile_color = if selection.0 == Some(cell) {
            Color::srgb(0.51, 0.39, 0.60)
        } else if (cell.x + cell.y).is_multiple_of(2) {
            Color::srgb(0.17, 0.13, 0.24)
        } else {
            Color::srgb(0.13, 0.10, 0.19)
        };
        commands.spawn((
            TileVisual,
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
                    TileVisual,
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
}
