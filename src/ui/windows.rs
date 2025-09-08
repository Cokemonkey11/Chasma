// src/ui/windows.rs
use bevy::prelude::*;

pub struct GameUiPlugin;

impl Plugin for GameUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ZOrderCounter>()
            .add_systems(Startup, spawn_demo_windows)
            .add_systems(Update, (begin_drag, update_drag, end_drag))
            .add_systems(Update, (begin_resize, update_resize, end_resize))
            .add_systems(Update, focus_raised_on_click);
    }
}

// ---- Components & resources ----

#[derive(Resource, Default)]
struct ZOrderCounter(i32);

#[derive(Component)]
pub struct UiWindow {
    pub dragging: bool,
    pub drag_offset: Vec2,
    pub resizing: bool,
    pub min_size: Vec2,
}

#[derive(Component)]
pub struct TitleBar;

#[derive(Component)]
pub struct ResizeHandle; // bottom-right triangle/box

// ---- Spawner helpers ----

pub fn spawn_window(
    commands: &mut Commands,
    fonts: &Res<AssetServer>,
    title: &str,
    pos: Vec2,
    size: Vec2,
) -> Entity {
    let title_font: Handle<Font> = fonts.load("fonts/FiraSans-Bold.ttf");

    // Window root: absolutely positioned panel
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(pos.x),
            top: Val::Px(pos.y),
            width: Val::Px(size.x),
            height: Val::Px(size.y),
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.08, 0.08, 0.1)),
        BorderColor(Color::srgb(0.25, 0.25, 0.3)),
        Outline::default(),
        ZIndex(9999), // will be raised on focus
        UiWindow {
            dragging: false,
            drag_offset: Vec2::ZERO,
            resizing: false,
            min_size: Vec2::new(160.0, 120.0),
        },
        Name::new(format!("UI Window: {title}")),
        // This makes the UI block pointer events so clicks don’t pass to 3D
        FocusPolicy::Block,
    ))
    .with_children(|p| {
        // Title bar
        p.spawn((
            Node {
                height: Val::Px(28.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(8.0), Val::Px(0.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.12, 0.12, 0.15)),
            TitleBar,
            Interaction::default(),
        ))
        .with_children(|tb| {
            tb.spawn((
                Text::new(title.to_string()),
                TextFont { font: title_font, font_size: 16.0, ..default() },
                TextColor(Color::WHITE),
            ));
            // (Optional) Close/minimize buttons could go here
        });

        // Content
        p.spawn((
            Node {
                flex_grow: 1.0,
                padding: UiRect::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.1, 0.1, 0.12)),
            Name::new("Content"),
        ));

        // Resize handle (bottom-right)
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(0.0),
                bottom: Val::Px(0.0),
                width: Val::Px(18.0),
                height: Val::Px(18.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.25, 0.25, 0.3)),
            ResizeHandle,
            Interaction::default(),
            Name::new("ResizeHandle"),
        ));
    })
    .id()
}

fn spawn_demo_windows(mut commands: Commands, assets: Res<AssetServer>) {
    // One example window
    let _a = spawn_window(&mut commands, &assets, "Inventory", Vec2::new(40.0, 40.0), Vec2::new(420.0, 300.0));
    let _b = spawn_window(&mut commands, &assets, "Character", Vec2::new(500.0, 80.0), Vec2::new(360.0, 280.0));
}

// ---- Focus & Z ordering ----

fn focus_raised_on_click(
    mut zc: ResMut<ZOrderCounter>,
    mut q_windows: Query<(&mut ZIndex, &GlobalTransform, Entity), With<UiWindow>>,
    windows: Query<Entity, With<UiWindow>>,
    // Raise on any pointer press inside a window (title bar or body)
    mut interactions: Query<(&Interaction, &Parent), Or<(With<TitleBar>, With<ResizeHandle>)>>,
    mut root_node_interactions: Query<&Interaction, (With<Node>, Without<TitleBar>, Without<ResizeHandle>)>,
) {
    // Titlebar/handle clicks
    for (interaction, parent) in interactions.iter_mut() {
        if *interaction == Interaction::Pressed {
            if let Ok((mut zi, _, _e)) = q_windows.get_mut(parent.get()) {
                zc.0 += 1;
                zi.0 = zc.0;
            }
        }
    }
    // Click anywhere in a window body should also raise it
    for e in windows.iter() {
        if let Ok(mut zi) = q_windows.get_component_mut::<ZIndex>(e) {
            if let Ok(inter) = root_node_interactions.get_mut(e) {
                if *inter == Interaction::Pressed {
                    zc.0 += 1;
                    zi.0 = zc.0;
                }
            }
        }
    }
}

// ---- Dragging ----

fn begin_drag(
    mut q: Query<(&mut UiWindow, &mut Style, &Parent), With<TitleBar>>,
    mut windows: Query<&mut UiWindow, Without<TitleBar>>,
    mut ev_cursor: EventReader<CursorMoved>,
) {
    let mut cursor: Option<Vec2> = None;
    if let Some(ev) = ev_cursor.read().last() {
        cursor = Some(ev.position);
    }
    let Some(cursor) = cursor else { return; };

    for (mut win_tag, style, parent) in q.iter_mut() {
        // Only start drag when the title bar is pressed.
        // We rely on Interaction filter in `update_drag` to keep it clean.
        if !win_tag.dragging {
            // Compute offset from window top-left to cursor
            let left = px(style.left);
            let top = px(style.top);
            win_tag.dragging = true;
            win_tag.drag_offset = cursor - Vec2::new(left, top);

            // Ensure parent UiWindow knows it’s in a drag
            if let Ok(mut w) = windows.get_mut(parent.get()) {
                w.dragging = true;
                w.drag_offset = win_tag.drag_offset;
            }
        }
    }
}

fn update_drag(
    mut q: Query<(&mut Style, &mut UiWindow, &Children)>,
    mut titlebars: Query<&Interaction, With<TitleBar>>,
    mut ev_cursor: EventReader<CursorMoved>,
) {
    let Some(cursor) = ev_cursor.read().last().map(|e| e.position) else { return; };

    for (mut style, mut w, children) in q.iter_mut() {
        if !w.dragging { continue; }
        // Only drag while titlebar remains pressed
        let mut pressed = false;
        for &c in children.iter() {
            if let Ok(inter) = titlebars.get_mut(c) {
                if *inter == Interaction::Pressed { pressed = true; break; }
            }
        }
        if !pressed {
            w.dragging = false;
            continue;
        }

        let new_left = cursor.x - w.drag_offset.x;
        let new_top  = cursor.y - w.drag_offset.y;
        style.left = Val::Px(new_left.max(0.0));
        style.top  = Val::Px(new_top.max(0.0));
    }
}

fn end_drag(
    mut q: Query<&mut UiWindow>,
    buttons: Res<ButtonInput<MouseButton>>,
) {
    if buttons.just_released(MouseButton::Left) {
        for mut w in q.iter_mut() {
            w.dragging = false;
        }
    }
}

// ---- Resizing ----

fn begin_resize(
    mut q: Query<(&Parent, &Interaction), With<ResizeHandle>>,
    mut windows: Query<&mut UiWindow>,
) {
    for (parent, inter) in q.iter_mut() {
        if *inter == Interaction::Pressed {
            if let Ok(mut w) = windows.get_mut(parent.get()) {
                w.resizing = true;
            }
        }
    }
}

fn update_resize(
    mut q_windows: Query<(&mut Style, &mut UiWindow)>,
    mut handles: Query<&Interaction, With<ResizeHandle>>,
    parents: Query<&Parent, With<ResizeHandle>>,
    mut ev_cursor: EventReader<CursorMoved>,
) {
    let Some(cursor) = ev_cursor.read().last().map(|e| e.position) else { return; };

    for (mut style, mut w) in q_windows.iter_mut() {
        if !w.resizing { continue; }

        // Keep resizing while handle still pressed
        let mut still_pressed = false;
        for parent in parents.iter() {
            if let Ok(inter) = handles.get_mut(parent.get()) {
                if *inter == Interaction::Pressed { still_pressed = true; break; }
            }
        }
        if !still_pressed {
            w.resizing = false;
            continue;
        }

        // New width/height from current left/top and cursor
        let left = px(style.left);
        let top  = px(style.top);
        let mut w_px = (cursor.x - left).max(w.min_size.x);
        let mut h_px = (cursor.y - top).max(w.min_size.y);

        // Optional: clamp to screen
        w_px = w_px.clamp(w.min_size.x, 4096.0);
        h_px = h_px.clamp(w.min_size.y, 4096.0);

        style.width  = Val::Px(w_px);
        style.height = Val::Px(h_px);
    }
}

fn end_resize(
    mut q: Query<&mut UiWindow>,
    buttons: Res<ButtonInput<MouseButton>>,
) {
    if buttons.just_released(MouseButton::Left) {
        for mut w in q.iter_mut() {
            w.resizing = false;
        }
    }
}

// ---- tiny util ----
#[inline]
fn px(val: Val) -> f32 {
    match val { Val::Px(x) => x, _ => 0.0 }
}
