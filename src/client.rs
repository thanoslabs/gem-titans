use bevy::{prelude::*, window::PrimaryWindow};
use gem_titans::{
    board::{Board, Cell, Kind},
    movement::Drag,
    relic::Relic,
    resolution::suggested_swap,
    run::{
        ACQUIRE_PRICE, CONVERT_PRICE, DUPLICATE_PRICE, Encounter, Mode, Node, Phase, RELIC_PRICE,
        REMOVE_PRICE, Run,
    },
    trial::{CollectionEdit, Outcome, Trial},
};

#[derive(Resource)]
struct Game(Trial, Run);

#[derive(Resource, Default)]
struct Selection(Option<Cell>);

#[derive(Component)]
struct TileVisual(Cell);

#[derive(Resource, Default)]
struct Movement {
    drag: Option<Drag>,
}

#[derive(Component)]
struct TimerText;

#[derive(Component)]
struct ScoreText;

#[derive(Resource)]
struct Seed(u64);

#[derive(Resource, Default)]
struct Playback {
    elapsed: f32,
    active: bool,
    fast: bool,
}

impl Playback {
    fn frame(&self) -> usize {
        (self.elapsed / 0.38) as usize
    }
}

#[derive(Component)]
struct Slide {
    target: Vec3,
}

#[derive(Component)]
struct CascadeText;

#[derive(Component)]
struct TutorialText;

#[derive(Component)]
struct RelicText;

#[derive(Component)]
struct PoolText;

#[derive(Resource, Default)]
struct Crafting {
    source: usize,
    destination: usize,
    message: String,
}

const BOARD_CENTER: Vec2 = Vec2::new(25., 15.);
const BOARD_EXTENT: f32 = 448.;

pub fn install(app: &mut App) {
    app.insert_resource(Game(
        Trial::new(8, 8, 42).expect("valid starting trial"),
        Run::new(42),
    ))
    .insert_resource(Seed(42))
    .init_resource::<Selection>()
    .init_resource::<Movement>()
    .init_resource::<Playback>()
    .init_resource::<Crafting>()
    .add_systems(Startup, setup)
    .add_systems(
        Update,
        (
            restart,
            relic_input,
            craft_input,
            drag_input,
            advance_playback,
            run_input,
            render,
            map_overlay,
            slide,
            timer_text,
            score_text,
            cascade_text,
            relic_text,
            pool_text,
            tutorial_text,
        )
            .chain(),
    );
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    label(&mut commands, "GEM TITANS", -340., 268., 28.);
    commands.spawn((
        TimerText,
        Text2d::new("9.0s"),
        TextFont {
            font_size: 22.,
            ..default()
        },
        TextColor(Color::srgb(0.50, 0.85, 0.70)),
        Transform::from_xyz(25., 268., 5.),
    ));
    commands.spawn((
        ScoreText,
        Text2d::new(""),
        TextFont {
            font_size: 15.,
            ..default()
        },
        TextColor(Color::srgb(0.95, 0.81, 0.55)),
        Transform::from_xyz(-337., 90., 5.),
    ));
    label(&mut commands, "COLOSSUS", 350., 235., 19.);
    label(&mut commands, "RELICS", 350., 140., 18.);
    commands.spawn((
        RelicText,
        Text2d::new(""),
        TextFont {
            font_size: 13.,
            ..default()
        },
        TextColor(Color::srgb(0.78, 0.72, 0.92)),
        Transform::from_xyz(354., -25., 5.),
    ));
    commands.spawn((
        PoolText,
        Text2d::new(""),
        TextFont {
            font_size: 12.,
            ..default()
        },
        TextColor(Color::srgb(0.78, 0.72, 0.92)),
        Transform::from_xyz(-337., -215., 5.),
    ));
    commands.spawn((
        TutorialText,
        Text2d::new("CONSUMABLES"),
        TextFont {
            font_size: 13.,
            ..default()
        },
        TextColor(Color::srgb(0.95, 0.81, 0.55)),
        Transform::from_xyz(25., -250., 5.),
    ));
    commands.spawn((
        CascadeText,
        Text2d::new(""),
        TextFont {
            font_size: 23.,
            ..default()
        },
        TextColor(Color::srgb(1., 0.78, 0.38)),
        Transform::from_xyz(25., -283., 5.),
    ));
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

// Bevy injects each resource/query independently into this input system.
#[allow(clippy::too_many_arguments)]
fn drag_input(
    mouse: Res<ButtonInput<MouseButton>>,
    time: Res<Time<Real>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    mut game: ResMut<Game>,
    mut selection: ResMut<Selection>,
    mut movement: ResMut<Movement>,
    mut playback: ResMut<Playback>,
) {
    if playback.active || game.1.phase() != Phase::Trial {
        return;
    }
    let (Ok(window), Ok((camera, transform))) = (windows.single(), cameras.single()) else {
        return;
    };
    let now = time.elapsed().as_millis() as u64;
    let target = window
        .cursor_position()
        .and_then(|p| camera.viewport_to_world_2d(transform, p).ok())
        .and_then(|p| cell_at(game.0.board(), p));
    if mouse.just_pressed(MouseButton::Left) && window.focused {
        movement.drag = target.and_then(|cell| game.0.begin_drag(cell));
        selection.0 = movement.drag.as_ref().map(Drag::held);
    }
    let Some(drag) = movement.drag.as_mut() else {
        return;
    };
    if window.focused && !drag.expired(now) && mouse.pressed(MouseButton::Left) {
        if let Some(cell) = target
            && cell != drag.held()
        {
            game.0.move_drag(drag, cell, now);
            selection.0 = Some(drag.held());
        }
    } else {
        if let Some(drag) = movement.drag.take() {
            let committed = drag.swaps() > 0;
            game.0.finish_drag(drag);
            if committed && !game.0.last.waves.is_empty() {
                playback.elapsed = 0.;
                playback.active = true;
            }
        }
        selection.0 = None;
    }
}

fn timer_text(
    game: Res<Game>,
    time: Res<Time<Real>>,
    movement: Res<Movement>,
    mut labels: Query<&mut Text2d, With<TimerText>>,
) {
    let now = time.elapsed().as_millis() as u64;
    let remaining = movement
        .drag
        .as_ref()
        .map_or(game.0.drag_ms(), |drag| drag.remaining_ms(now));
    for mut label in &mut labels {
        let value = format!("MOVE TIME  {:.1}s", remaining as f32 / 1000.);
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

fn craft_input(
    keys: Res<ButtonInput<KeyCode>>,
    playback: Res<Playback>,
    movement: Res<Movement>,
    seed: Res<Seed>,
    mut crafting: ResMut<Crafting>,
    mut game: ResMut<Game>,
) {
    let sandbox = game.1.mode() == Mode::Sandbox;
    let crafting_visit = game.1.visiting(Encounter::Forge) || game.1.visiting(Encounter::Shrine);
    if playback.active
        || movement.drag.is_some()
        || !game.0.can_edit_build()
        || (!sandbox && !crafting_visit)
    {
        return;
    }
    if keys.just_pressed(KeyCode::KeyZ) {
        crafting.source = (crafting.source + 1) % Kind::ALL.len();
    }
    if keys.just_pressed(KeyCode::KeyX) {
        crafting.destination = (crafting.destination + 1) % Kind::ALL.len();
    }
    let from = Kind::ALL[crafting.source];
    let to = Kind::ALL[crafting.destination];
    for (key, edit) in [
        (KeyCode::KeyB, CollectionEdit::Remove(from)),
        (KeyCode::KeyC, CollectionEdit::Convert(from, to)),
        (KeyCode::KeyV, CollectionEdit::Duplicate(from)),
        (KeyCode::KeyN, CollectionEdit::Acquire(from)),
    ] {
        if keys.just_pressed(key) {
            let Game(trial, run) = &mut *game;
            let success = if sandbox {
                trial.craft(edit, seed.0.wrapping_add(1))
            } else {
                run.craft(edit, trial)
            };
            crafting.message = if success {
                "Collection updated".into()
            } else {
                "Invalid edit or insufficient Flux".into()
            };
        }
    }
}

fn pool_text(
    game: Res<Game>,
    crafting: Res<Crafting>,
    mut labels: Query<&mut Text2d, With<PoolText>>,
) {
    if !game.is_changed() && !crafting.is_changed() {
        return;
    }
    let [r, s, e, a, t, o] = game.0.composition();
    let value = format!(
        "COLLECTION {}\nRuby {r}  Sapphire {s}\nEmerald {e}  Amethyst {a}\nTopaz {t}  Amber {o}\n\nZ: {:?}  X: {:?}\nB remove  C convert\nV duplicate  N acquire\n{}",
        r + s + e + a + t + o,
        Kind::ALL[crafting.source],
        Kind::ALL[crafting.destination],
        if (game.1.mode() == Mode::Sandbox && game.0.can_edit_build())
            || game.1.visiting(Encounter::Forge)
            || game.1.visiting(Encounter::Shrine)
        {
            crafting.message.as_str()
        } else {
            "Crafting locked"
        }
    );
    for mut label in &mut labels {
        label.0 = value.clone();
    }
}

fn relic_input(
    keys: Res<ButtonInput<KeyCode>>,
    playback: Res<Playback>,
    movement: Res<Movement>,
    mut game: ResMut<Game>,
    mut crafting: ResMut<Crafting>,
) {
    if playback.active || movement.drag.is_some() || !game.0.can_edit_build() {
        return;
    }
    let sandbox = game.1.mode() == Mode::Sandbox;
    let shop = game.1.visiting(Encounter::Sanctum);
    for (key, relic) in [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
    ]
    .into_iter()
    .zip(Relic::ALL)
    {
        if keys.just_pressed(key) {
            if sandbox {
                game.0.toggle_relic(relic);
            } else if shop {
                let Game(trial, run) = &mut *game;
                crafting.message = if run.buy_relic(relic, trial) {
                    "Relic acquired".into()
                } else {
                    "Already owned, full or insufficient Flux".into()
                };
            }
        }
    }
    if keys.just_pressed(KeyCode::KeyQ) {
        game.0.rotate_relics();
    }
}

fn relic_text(game: Res<Game>, mut labels: Query<&mut Text2d, With<RelicText>>) {
    if !game.is_changed() {
        return;
    }
    let equipped = game.0.relics().equipped();
    let mut value = String::new();
    for (index, relic) in Relic::ALL.into_iter().enumerate() {
        let slot = equipped.iter().position(|&r| r == relic);
        let marker = slot.map_or("-".into(), |i| format!("#{}", i + 1));
        value.push_str(&format!(
            "{}  {}  {}\n{}\n\n",
            index + 1,
            marker,
            relic.name(),
            relic.description()
        ));
    }
    value.push_str(
        if game.1.mode() == Mode::Sandbox && game.0.can_edit_build() {
            "1-5: Equip / remove\nQ: Rotate order"
        } else {
            "Q: Rotate before trial"
        },
    );
    for mut label in &mut labels {
        label.0 = value.clone();
    }
}

fn advance_playback(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    game: Res<Game>,
    mut playback: ResMut<Playback>,
) {
    if keys.just_pressed(KeyCode::KeyF) {
        playback.fast = !playback.fast;
    }
    if playback.active {
        let speed = if playback.fast { 3. } else { 1. };
        playback.elapsed += time.delta_secs() * speed;
        if playback.frame() >= game.0.last.waves.len() {
            playback.active = false;
        }
    }
}

fn slide(time: Res<Time>, mut sprites: Query<(&Slide, &mut Transform)>) {
    let amount = (time.delta_secs() * 24.).min(1.);
    for (slide, mut transform) in &mut sprites {
        transform.translation = transform.translation.lerp(slide.target, amount);
    }
}

fn cascade_text(
    game: Res<Game>,
    playback: Res<Playback>,
    mut labels: Query<&mut Text2d, With<CascadeText>>,
) {
    let value = if playback.active {
        let depth = playback.frame();
        let wave = &game.0.last.waves[depth];
        format!("CHAIN {}  +{}", depth + 1, game.0.wave_score(wave, depth))
    } else if playback.fast {
        "F: Normal animations".into()
    } else {
        "F: Fast animations".into()
    };
    for mut label in &mut labels {
        if label.0 != value {
            label.0 = value.clone();
        }
    }
}

struct RenderFrame(Board, Option<Cell>, Vec<usize>);

fn render(
    mut commands: Commands,
    game: Res<Game>,
    selection: Res<Selection>,
    visuals: Query<(Entity, &TileVisual)>,
    playback: Res<Playback>,
    mut previous: Local<Option<RenderFrame>>,
) {
    let mut marked = Vec::new();
    let board = if playback.active {
        let wave = &game.0.last.waves[playback.frame()];
        if playback.elapsed % 0.38 < 0.16 {
            marked.extend(wave.formations.iter().flat_map(|f| f.cells.iter().copied()));
            &wave.before
        } else {
            &wave.after
        }
    } else {
        game.0.board()
    };
    if !playback.active
        && game.1.mode() == Mode::Tutorial
        && game.1.phase() == Phase::Trial
        && selection.0.is_none()
        && let Some((a, b)) = suggested_swap(board)
    {
        marked.extend([board.index(a).unwrap(), board.index(b).unwrap()]);
    }
    if previous
        .as_ref()
        .is_some_and(|RenderFrame(old, selected, marks)| {
            old == board && *selected == selection.0 && *marks == marked
        })
    {
        return;
    }
    let size = cell_size(board);
    for (i, gem) in board.gems().iter().enumerate() {
        let cell = Cell {
            x: i % board.width(),
            y: i / board.width(),
        };
        if previous
            .as_ref()
            .is_some_and(|RenderFrame(old, selected, marks)| {
                old.gem(cell) == Some(*gem)
                    && (*selected == Some(cell)) == (selection.0 == Some(cell))
                    && marks.contains(&i) == marked.contains(&i)
            })
        {
            continue;
        }
        for (entity, visual) in &visuals {
            if visual.0 == cell {
                commands.entity(entity).despawn();
            }
        }
        let p = cell_position(board, cell);
        let tile_color = if marked.contains(&i) {
            Color::srgb(0.95, 0.80, 0.48)
        } else if selection.0 == Some(cell) {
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
        let origin = previous.as_ref().map_or(p, |RenderFrame(old, _, _)| {
            old.gems()
                .iter()
                .position(|g| g.id == gem.id)
                .map_or(p + Vec2::Y * size, |index| {
                    cell_position(
                        old,
                        Cell {
                            x: index % old.width(),
                            y: index / old.width(),
                        },
                    )
                })
        });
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
                let offset = Vec2::new((x as f32 - 3.) * pixel, (3. - y as f32) * pixel);
                commands.spawn((
                    TileVisual(cell),
                    Sprite::from_color(color, Vec2::splat(pixel)),
                    Transform::from_translation((origin + offset).extend(1.)),
                    Slide {
                        target: (p + offset).extend(1.),
                    },
                ));
            }
        }
    }
    *previous = Some(RenderFrame(board.clone(), selection.0, marked));
}

fn restart(
    keys: Res<ButtonInput<KeyCode>>,
    mut seed: ResMut<Seed>,
    mut game: ResMut<Game>,
    mut movement: ResMut<Movement>,
    mut selection: ResMut<Selection>,
    mut playback: ResMut<Playback>,
) {
    if keys.just_pressed(KeyCode::KeyR)
        || keys.just_pressed(KeyCode::KeyS)
        || keys.just_pressed(KeyCode::KeyT)
    {
        seed.0 = seed.0.wrapping_add(1);
        if let Some(trial) = Trial::new(8, 8, seed.0) {
            game.0 = trial;
            game.1 = if keys.just_pressed(KeyCode::KeyT) {
                Run::tutorial(seed.0)
            } else if keys.just_pressed(KeyCode::KeyS) {
                Run::sandbox(seed.0)
            } else {
                Run::new(seed.0)
            };
            playback.active = false;
            movement.drag = None;
            selection.0 = None;
        }
    }
}

fn score_text(
    game: Res<Game>,
    playback: Res<Playback>,
    mut labels: Query<&mut Text2d, With<ScoreText>>,
) {
    if !game.is_changed() && !playback.is_changed() {
        return;
    }
    let trial = &game.0;
    let status = if playback.active {
        "Resolving..."
    } else {
        match trial.outcome {
            Outcome::Playing => "Drag to match",
            Outcome::Won if game.1.mode() == Mode::Sandbox => "CLEARED!\nEnter: sandbox next",
            Outcome::Won => "CLEARED!",
            Outcome::Lost => "TRIAL FAILED",
            Outcome::InvalidBoard => "BOARD BLOCKED",
        }
    };
    let combos: usize = trial.last.waves.iter().map(|w| w.formations.len()).sum();
    let value = format!(
        "STAGE {}\n{}\nFLUX {}\n\nTARGET\n{}\n\nSCORE\n{}\n\nTURNS\n{}\n\nLAST +{}\nCHAINS {}\nCOMBOS {}\n\n{}\nR: New run\nS: Sandbox\nT: Tutorial",
        trial.stage.number,
        trial.stage.name(),
        game.1.flux(),
        trial.stage.target,
        if playback.active {
            let earned = trial
                .last
                .waves
                .iter()
                .take(playback.frame() + 1)
                .enumerate()
                .fold(0_u64, |total, (depth, wave)| {
                    total.saturating_add(trial.wave_score(wave, depth))
                });
            trial
                .score
                .saturating_sub(trial.last_score)
                .saturating_add(earned)
        } else {
            trial.score
        },
        trial.turns_left,
        trial.last_score,
        trial.last.waves.len(),
        combos,
        status
    );
    for mut label in &mut labels {
        label.0 = value.clone();
    }
}

#[derive(Component)]
struct MapVisual;

fn node_position(game: &Run, node: Node) -> Vec2 {
    let width = game.map.layers()[node.layer].len() as f32;
    Vec2::new(
        25. + (node.lane as f32 + 0.5 - width / 2.) * 140.,
        -145. + node.layer as f32 * 78.,
    )
}

fn run_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    playback: Res<Playback>,
    mut game: ResMut<Game>,
) {
    if playback.active {
        return;
    }
    let Game(trial, run) = &mut *game;
    if run.phase() == Phase::Trial {
        if run.mode() == Mode::Sandbox {
            if keys.just_pressed(KeyCode::Enter)
                && let Some(next) =
                    trial.next_stage(run.seed.wrapping_add(u64::from(trial.stage.number)))
            {
                *trial = next;
            }
        } else {
            run.settle(trial);
        }
        return;
    }
    if run.phase() == Phase::Reward {
        for (index, key) in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3]
            .into_iter()
            .enumerate()
        {
            if keys.just_pressed(key) {
                run.choose_reward(index, trial);
                break;
            }
        }
        return;
    }
    if run.phase() == Phase::Visit && keys.just_pressed(KeyCode::Enter) {
        run.leave_visit();
        return;
    }
    let available = run.available();
    let mut chosen = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3]
        .into_iter()
        .zip(&available)
        .find_map(|(key, node)| keys.just_pressed(key).then_some(node.id));
    if mouse.just_pressed(MouseButton::Left)
        && let (Ok(window), Ok((camera, transform))) = (windows.single(), cameras.single())
        && let Some(pos) = window.cursor_position()
        && let Ok(world) = camera.viewport_to_world_2d(transform, pos)
    {
        chosen = available.iter().find_map(|&node| {
            let delta = (world - node_position(run, node)).abs();
            (delta.x < 65. && delta.y < 33.).then_some(node.id)
        });
    }
    if let Some(id) = chosen {
        run.choose(id, trial);
    }
}

fn map_label(commands: &mut Commands, text: String, pos: Vec2, size: f32, color: Color) {
    commands.spawn((
        MapVisual,
        Text2d::new(text),
        TextFont {
            font_size: size,
            ..default()
        },
        TextColor(color),
        Transform::from_translation(pos.extend(23.)),
    ));
}

fn map_overlay(
    mut commands: Commands,
    game: Res<Game>,
    crafting: Res<Crafting>,
    visuals: Query<Entity, With<MapVisual>>,
    mut previous: Local<Option<Run>>,
) {
    let run = &game.1;
    if previous.as_ref() == Some(run) && !(run.phase() == Phase::Visit && crafting.is_changed()) {
        return;
    }
    *previous = Some(run.clone());
    for entity in &visuals {
        commands.entity(entity).despawn();
    }
    if run.phase() == Phase::Trial {
        return;
    }
    let gold = Color::srgb(0.95, 0.81, 0.55);
    let muted = Color::srgb(0.58, 0.55, 0.68);
    commands.spawn((
        MapVisual,
        Sprite::from_color(Color::srgb(0.12, 0.08, 0.19), Vec2::new(454., 452.)),
        Transform::from_xyz(25., 15., 20.),
    ));
    match run.phase() {
        Phase::Reward => {
            map_label(
                &mut commands,
                format!(
                    "TRIAL CLEARED\n+{} Flux  |  Balance {}",
                    run.last_earned(),
                    run.flux()
                ),
                Vec2::new(25., 150.),
                21.,
                gold,
            );
            for (index, reward) in run.rewards().iter().enumerate() {
                map_label(
                    &mut commands,
                    format!("[{}] {}", index + 1, reward.name()),
                    Vec2::new(25., 60. - index as f32 * 85.),
                    16.,
                    gold,
                );
            }
            map_label(
                &mut commands,
                if run.mode() == Mode::Tutorial {
                    "TUTORIAL: Choose a relic or Flux (1-3)".into()
                } else {
                    "Choose one reward (1-3)".into()
                },
                Vec2::new(25., -175.),
                14.,
                muted,
            );
        }
        Phase::Map => {
            map_label(
                &mut commands,
                format!("ASCENSION I   |   {} Flux", run.flux()),
                Vec2::new(25., 216.),
                18.,
                gold,
            );
            let available = run.available();
            for node in run.map.layers().iter().flatten() {
                let from = node_position(run, *node);
                for next in run.map.outgoing(Some(node.id)) {
                    let to = node_position(run, next);
                    let delta = to - from;
                    let color = if run.path().contains(&node.id) && run.path().contains(&next.id) {
                        gold
                    } else {
                        Color::srgb(0.29, 0.23, 0.39)
                    };
                    commands.spawn((
                        MapVisual,
                        Sprite::from_color(color, Vec2::new(delta.length(), 2.)),
                        Transform::from_translation(((from + to) / 2.).extend(21.))
                            .with_rotation(Quat::from_rotation_z(delta.y.atan2(delta.x))),
                    ));
                }
                let index = available.iter().position(|n| n.id == node.id);
                let color = if index.is_some() {
                    Color::srgb(0.30, 0.39, 0.36)
                } else if run.path().contains(&node.id) {
                    Color::srgb(0.36, 0.27, 0.17)
                } else {
                    Color::srgb(0.19, 0.14, 0.28)
                };
                commands.spawn((
                    MapVisual,
                    Sprite::from_color(color, Vec2::new(128., 62.)),
                    Transform::from_translation(from.extend(22.)),
                ));
                let prefix = index.map_or(String::new(), |i| format!("[{}] ", i + 1));
                let detail = if node.encounter.combat() {
                    format!(
                        "{} pts / +{}F\n{}",
                        node.stage.target,
                        node.encounter.base_flux(),
                        node.stage.name()
                    )
                } else {
                    "Build encounter".into()
                };
                map_label(
                    &mut commands,
                    format!("{prefix}{}\n{detail}", node.encounter.name()),
                    from,
                    11.,
                    if index.is_some() { gold } else { muted },
                );
            }
            map_label(
                &mut commands,
                if run.mode() == Mode::Tutorial {
                    if run.path().is_empty() {
                        "TUTORIAL: Choose a lit trial (click or 1-3)".into()
                    } else {
                        "TUTORIAL: Choose a lit build encounter".into()
                    }
                } else {
                    "Click / 1-3 to choose   T: Tutorial".into()
                },
                Vec2::new(25., -195.),
                13.,
                gold,
            );
        }
        Phase::Visit => {
            let Some(node) = run.current() else {
                return;
            };
            map_label(
                &mut commands,
                format!("{}   |   {} Flux", node.encounter.name(), run.flux()),
                Vec2::new(25., 183.),
                21.,
                gold,
            );
            match node.encounter {
                Encounter::Sanctum => {
                    for (index, relic) in Relic::ALL.into_iter().enumerate() {
                        let price = if game.0.relics().equipped().contains(&relic) {
                            "Owned".into()
                        } else {
                            format!("{RELIC_PRICE} Flux")
                        };
                        map_label(
                            &mut commands,
                            format!(
                                "[{}] {}  •  {price}\n{}",
                                index + 1,
                                relic.name(),
                                relic.description()
                            ),
                            Vec2::new(25., 120. - index as f32 * 55.),
                            14.,
                            gold,
                        );
                    }
                }
                Encounter::Forge | Encounter::Shrine => {
                    let source = Kind::ALL[crafting.source];
                    let destination = Kind::ALL[crafting.destination];
                    let options = if node.encounter == Encounter::Forge {
                        format!(
                            "X: Target {destination:?}\nC: Convert ({CONVERT_PRICE} Flux)\nV: Duplicate ({DUPLICATE_PRICE} Flux)\nN: Acquire ({ACQUIRE_PRICE} Flux)"
                        )
                    } else {
                        format!("B: Remove ({REMOVE_PRICE} Flux)")
                    };
                    map_label(
                        &mut commands,
                        format!("Z: Source {source:?}\n{options}"),
                        Vec2::new(25., 30.),
                        20.,
                        gold,
                    );
                }
                _ => {}
            }
            map_label(
                &mut commands,
                crafting.message.clone(),
                Vec2::new(25., -145.),
                12.,
                muted,
            );
            map_label(
                &mut commands,
                if run.mode() == Mode::Tutorial {
                    "Try an upgrade, then Enter to finish training".into()
                } else {
                    "Enter: Leave encounter".into()
                },
                Vec2::new(25., -185.),
                14.,
                gold,
            );
        }
        Phase::Complete => map_label(
            &mut commands,
            if run.mode() == Mode::Tutorial {
                "TUTORIAL COMPLETE!\nR: Start a real run\nT: Practice again".into()
            } else {
                "ASCENSION CLEARED!\nR: New run".into()
            },
            BOARD_CENTER,
            25.,
            gold,
        ),
        Phase::Failed => map_label(
            &mut commands,
            "RUN ENDED\nR: New run".into(),
            BOARD_CENTER,
            25.,
            gold,
        ),
        Phase::Trial => {}
    }
}

fn tutorial_text(
    game: Res<Game>,
    selection: Res<Selection>,
    playback: Res<Playback>,
    mut labels: Query<&mut Text2d, With<TutorialText>>,
) {
    let message = if game.1.mode() != Mode::Tutorial {
        "CONSUMABLES"
    } else if playback.active {
        "Matches clear, gems fall, and chain reactions multiply score."
    } else if game.1.phase() != Phase::Trial {
        "T: Retry tutorial  |  R: Start an adventure"
    } else if selection.0.is_some() {
        "Drag across adjacent gems. Release to resolve your move."
    } else {
        "Hold a glowing gem, drag onto the other, then release."
    };
    for mut label in &mut labels {
        if label.0 != message {
            label.0 = message.into();
        }
    }
}
