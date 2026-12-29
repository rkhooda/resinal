mod art_renderer;

use macroquad::prelude::*;
use resinal::{
    art::Density,
    audio::{AudioControls, AudioEngine},
    camera::Camera,
    config,
    game::{Action, Game},
    lighting::Light,
    visibility::{Discovery, LitRoom, Perception, Vision},
    weather::Weather,
    world::{Terrain, World},
};

fn window_conf() -> Conf {
    Conf {
        window_title: "Resinal".into(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        ..Default::default()
    }
}
fn color(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}
fn hash(x: i32, y: i32) -> u32 {
    (x as u32).wrapping_mul(0x8da6b343) ^ (y as u32).wrapping_mul(0xd8163841)
}
fn appearance(t: Terrain, x: i32, y: i32, time: f64) -> (char, Color, Color) {
    let h = hash(x, y);
    let pick = |s: &[u8], index: usize| s[index % s.len()] as char;
    match t {
        Terrain::Grass => {
            let sway = if h.is_multiple_of(13) {
                (time / 2.4 + (h % 7) as f64).floor() as usize
            } else {
                0
            };
            (
                pick(b",.';:|/\\", h as usize + sway),
                color(57 + (h % 15) as u8, 76 + (h % 20) as u8, 48),
                color(19, 29 + (h % 5) as u8, 22),
            )
        }
        Terrain::Path => (
            pick(b".,'`:;-", h as usize),
            color(113 + (h % 19) as u8, 94, 70),
            color(48 + (h % 7) as u8, 40, 31),
        ),
        Terrain::Water => (
            pick(b"~--.", h as usize),
            color(87, 111 + (h % 15) as u8, 116),
            color(25, 42, 48),
        ),
        Terrain::Tree => (
            pick(b"&%Y*", h as usize),
            color(54 + (h % 18) as u8, 77 + (h % 24) as u8, 51),
            color(14, 25, 18),
        ),
        Terrain::Rock => (
            pick(b"%#*", h as usize),
            color(110, 112, 100),
            color(37, 41, 35),
        ),
        Terrain::Fence => (
            pick(b"|=|+", h as usize),
            color(140, 113, 78),
            color(38, 34, 27),
        ),
        Terrain::Wall => (
            if y == 34 && (x == 62 || x == 69) {
                '='
            } else {
                pick(b"#%|", h as usize)
            },
            color(126, 102, 73),
            color(42, 32, 26),
        ),
        Terrain::Floor => (
            match (x, y) {
                (62, 35) | (63, 35) => '=', // bed
                (67, 37) => 'T',            // table
                (68, 38) => 'h',            // chair
                (69, 35) | (70, 35) => 'E', // shelves
                (65, 38) => '*',            // lamp
                (62, 40) => 'o',            // keepsake
                _ => {
                    if y % 2 == 0 {
                        '-'
                    } else {
                        '.'
                    }
                }
            },
            color(110, 90, 65),
            color(38, 32, 26),
        ),
    }
}
fn shade(c: Color, light: f32, remembered: bool) -> Color {
    if remembered {
        let grey = (c.r + c.g + c.b) / 3.0;
        return Color::new(grey * 0.16, grey * 0.18, grey * 0.17, 1.0);
    }
    let base = 0.055 + light * 0.90;
    Color::new(
        (c.r * base + light * 0.09).min(1.0),
        (c.g * base + light * 0.045).min(1.0),
        (c.b * base).min(1.0),
        1.0,
    )
}
fn text(s: &str, x: f32, y: f32, size: u16, c: Color) {
    draw_text_ex(
        s,
        x,
        y,
        TextParams {
            font_size: size,
            color: c,
            ..Default::default()
        },
    );
}
#[macroquad::main(window_conf)]
async fn main() {
    let showcase = std::env::args().any(|arg| arg == "--showcase");
    let map = if showcase {
        include_str!("../assets/showcase.json")
    } else {
        include_str!("../assets/map.json")
    };
    let world = World::load(map).expect("embedded map must be valid");
    let mut game = Game::new(world);
    let mut artwork = art_renderer::ArtRenderer::new(Density::Eight);
    let mut camera = Camera::new(game.player.x, game.player.y);
    let mut vision = Vision::new(&game.world);
    let mut perception = Perception::new(&game.world);
    let cabin_room = LitRoom::new(&game.world, [65, 38]);
    let mut cabin_vision = Vision::new(&game.world);
    cabin_vision.update(&game.world, [65, 38], 9);
    let mut lantern = Light {
        id: 1,
        position: [game.player.x, game.player.y],
        radius: 17.0,
        intensity: 1.0,
        enabled: true,
    };
    let cabin = Light {
        id: 2,
        position: [65.5, 38.5],
        radius: 9.0,
        intensity: 0.85,
        enabled: true,
    };
    let mut weather = Weather::default();
    let audio = match AudioEngine::start() {
        Ok(engine) => Some(engine),
        Err(err) => {
            eprintln!("Audio unavailable: {err}");
            None
        }
    };
    let mut muted = false;
    let (mut master, mut ambient, mut effects) = (0.5_f32, 0.5_f32, 0.5_f32);
    let mut zoom = config::ZOOM;
    let mut fps_limit = 60_u32;
    let mut menu_item = 0_usize;
    let mut lighting_low = false;
    let mut animation = true;
    let mut paused = false;
    let mut debug = false;
    let mut debug_full = false;
    let mut debug_collision = false;
    let mut debug_fov = false;
    let mut debug_light = false;
    let mut time = 0.0f64;
    loop {
        let frame_started = std::time::Instant::now();
        let frame_dt = get_frame_time();
        let dt = frame_dt.clamp(0.0, 0.1);
        if is_key_pressed(KeyCode::Escape) {
            paused = !paused;
        }
        if paused {
            if is_key_pressed(KeyCode::Up) {
                menu_item = (menu_item + 8) % 9;
            }
            if is_key_pressed(KeyCode::Down) {
                menu_item = (menu_item + 1) % 9;
            }
            let delta = if is_key_pressed(KeyCode::Right) {
                0.1
            } else if is_key_pressed(KeyCode::Left) {
                -0.1
            } else {
                0.0
            };
            if delta != 0.0 {
                match menu_item {
                    0 => master = (master + delta).clamp(0.0, 1.0),
                    1 => ambient = (ambient + delta).clamp(0.0, 1.0),
                    2 => effects = (effects + delta).clamp(0.0, 1.0),
                    3 => muted = !muted,
                    4 => lighting_low = !lighting_low,
                    5 => {
                        if !weather.rain {
                            weather.rain = true;
                            weather.reduced = true;
                        } else if weather.reduced {
                            weather.reduced = false;
                        } else {
                            weather.rain = false;
                        }
                    }
                    6 => weather.fog = !weather.fog,
                    7 => animation = !animation,
                    _ => fps_limit = if fps_limit == 60 { 30 } else { 60 },
                }
            }
        }
        if is_key_pressed(KeyCode::LeftBracket) {
            zoom = (zoom - 0.1).max(config::MIN_ZOOM);
        }
        if is_key_pressed(KeyCode::RightBracket) {
            zoom = (zoom + 0.1).min(config::MAX_ZOOM);
        }
        if is_key_pressed(KeyCode::R) {
            weather.rain = !weather.rain;
        }
        if is_key_pressed(KeyCode::F) {
            weather.fog = !weather.fog;
        }
        if is_key_pressed(KeyCode::G) {
            weather.reduced = !weather.reduced;
        }
        if is_key_pressed(KeyCode::M) {
            muted = !muted;
        }
        if is_key_pressed(KeyCode::L) {
            lantern.enabled = !lantern.enabled;
        }
        if is_key_pressed(KeyCode::F3) {
            debug = !debug;
        }
        if debug {
            if is_key_pressed(KeyCode::Key1) {
                debug_full = !debug_full;
            }
            if is_key_pressed(KeyCode::Key2) {
                debug_collision = !debug_collision;
            }
            if is_key_pressed(KeyCode::Key3) {
                debug_fov = !debug_fov;
            }
            if is_key_pressed(KeyCode::Key5) {
                artwork.set_density(if artwork.density == Density::Eight {
                    Density::Four
                } else {
                    Density::Eight
                });
            }
            if is_key_pressed(KeyCode::Key4) {
                debug_light = !debug_light;
            }
        }
        if paused && is_key_pressed(KeyCode::Q) {
            break;
        }
        let previous = [game.player.x, game.player.y];
        if !paused {
            let x = (is_key_down(KeyCode::D) || is_key_down(KeyCode::Right)) as i32
                - (is_key_down(KeyCode::A) || is_key_down(KeyCode::Left)) as i32;
            let y = (is_key_down(KeyCode::S) || is_key_down(KeyCode::Down)) as i32
                - (is_key_down(KeyCode::W) || is_key_down(KeyCode::Up)) as i32;
            game.update(
                Action {
                    x: x as f32,
                    y: y as f32,
                },
                dt,
            );
            time += dt as f64;
        }
        if let Some(engine) = &audio {
            let controls = &engine.controls;
            AudioControls::set(&controls.master, if muted { 0.0 } else { master });
            AudioControls::set(&controls.ambient, ambient);
            AudioControls::set(&controls.effects, effects);
            AudioControls::set(&controls.rain, weather.rain_count(time) as f32 / 96.0);
            AudioControls::set(&controls.lantern, if lantern.enabled { 1.0 } else { 0.0 });
            let px = game.player.x.floor() as i32;
            let py = game.player.y.floor() as i32;
            let cabin = (61..=70).contains(&px) && (35..=42).contains(&py);
            AudioControls::set(&controls.cabin, if cabin { 1.0 } else { 0.0 });
            let mut water = 0.0_f32;
            for y in py - 6..=py + 6 {
                for x in px - 6..=px + 6 {
                    if game.world.tile(x, y) == Some(Terrain::Water) {
                        let d = ((x - px) as f32).hypot((y - py) as f32);
                        water = water.max((1.0 - d / 7.0).max(0.0));
                    }
                }
            }
            AudioControls::set(&controls.water, water);
            AudioControls::set(
                &controls.moving,
                if !paused
                    && (game.player.x - previous[0]).hypot(game.player.y - previous[1]) > 0.001
                {
                    1.0
                } else {
                    0.0
                },
            );
            AudioControls::set(
                &controls.surface,
                if game.world.tile(px, py) == Some(Terrain::Floor) {
                    1.0
                } else {
                    0.0
                },
            );
        }
        lantern.position = [game.player.x, game.player.y];
        lantern.intensity =
            0.92 + 0.035 * (time as f32 * 1.7).sin() + 0.025 * (time as f32 * 2.73).sin();
        vision.update(
            &game.world,
            [game.player.x.floor() as i32, game.player.y.floor() as i32],
            20,
        );
        let illumination = |x: i32, y: i32| {
            let point = [x as f32 + 0.5, y as f32 + 0.5];
            let player_light = lantern.strength(point);
            let cabin_light = if cabin_vision.state(x, y) == Discovery::Visible {
                cabin.strength(point)
            } else {
                0.0
            };
            (player_light + cabin_light).min(1.0)
        };
        perception.update(&vision, illumination);
        perception.reveal_lit_room(
            &cabin_room,
            [game.player.x.floor() as i32, game.player.y.floor() as i32],
            &cabin_vision,
            |x, y| cabin.strength([x as f32 + 0.5, y as f32 + 0.5]),
        );
        let visual_light = |x, y| {
            if debug && debug_full {
                return 1.0;
            }
            let l = illumination(x, y);
            if lighting_low {
                (l * 8.0).round() / 8.0
            } else {
                l
            }
        };
        let screen = [screen_width(), screen_height()];
        let cell = [config::CELL_W * zoom, config::CELL_H * zoom];
        camera.update(
            [game.player.x, game.player.y],
            [screen[0] / cell[0], screen[1] / cell[1]],
            [game.world.width as f32, game.world.height as f32],
            dt,
        );
        let origin = camera.origin(screen, cell);
        let top = camera.screen_to_world([0.0, 0.0], screen, cell);
        let bottom = camera.screen_to_world(screen, screen, cell);
        let minx = (top[0].floor() as i32).max(0);
        let miny = (top[1].floor() as i32).max(0);
        let maxx = (bottom[0].ceil() as i32).min(game.world.width as i32);
        let maxy = (bottom[1].ceil() as i32).min(game.world.height as i32);
        artwork.prepare(&game.world, [minx, miny, maxx, maxy]);
        clear_background(color(2, 4, 3));
        let mut visible = 0;
        // Backgrounds and glyphs are separate layers; Macroquad batches consecutive draw calls.
        for y in miny..maxy {
            for x in minx..maxx {
                if let Some(t) = game.world.tile(x, y) {
                    let state = if debug && debug_full {
                        Discovery::Visible
                    } else {
                        perception.state(x, y)
                    };
                    if state == Discovery::Unexplored {
                        continue;
                    }
                    if !matches!(t, Terrain::Floor | Terrain::Wall) {
                        let light = visual_light(x, y);
                        artwork.draw(
                            [x, y],
                            [
                                origin[0] + x as f32 * cell[0],
                                origin[1] + y as f32 * cell[1],
                            ],
                            cell,
                            shade(WHITE, light, state == Discovery::Explored),
                        );
                        visible += 1;
                        continue;
                    }
                    let (_, _, bg) = appearance(
                        t,
                        x,
                        y,
                        if state == Discovery::Visible && animation {
                            time
                        } else {
                            0.0
                        },
                    );
                    let divisions = if state == Discovery::Visible && !lighting_low {
                        2
                    } else {
                        1
                    };
                    for sy in 0..divisions {
                        for sx in 0..divisions {
                            let light = if divisions == 2 && !(debug && debug_full) {
                                let point = [
                                    x as f32 + (sx as f32 + 0.5) / 2.0,
                                    y as f32 + (sy as f32 + 0.5) / 2.0,
                                ];
                                let cabin_light = if cabin_vision.state(x, y) == Discovery::Visible
                                {
                                    cabin.strength(point)
                                } else {
                                    0.0
                                };
                                (lantern.strength(point) + cabin_light).min(1.0)
                            } else {
                                visual_light(x, y)
                            };
                            let tint = shade(bg, light, state == Discovery::Explored);
                            draw_rectangle(
                                origin[0] + (x as f32 + sx as f32 / divisions as f32) * cell[0],
                                origin[1] + (y as f32 + sy as f32 / divisions as f32) * cell[1],
                                cell[0] / divisions as f32 + 0.5,
                                cell[1] / divisions as f32 + 0.5,
                                tint,
                            );
                        }
                    }
                    visible += 1;
                }
            }
        }
        for y in miny..maxy {
            for x in minx..maxx {
                if let Some(t) = game.world.tile(x, y) {
                    let state = if debug && debug_full {
                        Discovery::Visible
                    } else {
                        perception.state(x, y)
                    };
                    if state == Discovery::Unexplored {
                        continue;
                    }
                    if matches!(t, Terrain::Floor | Terrain::Wall) {
                        let (ch, fg, _) = appearance(
                            t,
                            x,
                            y,
                            if state == Discovery::Visible && animation {
                                time
                            } else {
                                0.0
                            },
                        );
                        let fg = shade(fg, visual_light(x, y), state == Discovery::Explored);
                        let mut buf = [0; 4];
                        text(
                            ch.encode_utf8(&mut buf),
                            origin[0] + x as f32 * cell[0] + 1.0,
                            origin[1] + (y + 1) as f32 * cell[1] - 3.0,
                            (cell[1] * 0.83) as u16,
                            fg,
                        );
                        // Secondary glyphs live inside the logical cell, preserving the visibility mask.
                        let detail = match t {
                            Terrain::Grass => {
                                if hash(x, y).is_multiple_of(3) {
                                    "\\"
                                } else {
                                    "."
                                }
                            }
                            Terrain::Path => {
                                if hash(x, y).is_multiple_of(4) {
                                    ","
                                } else {
                                    "."
                                }
                            }
                            Terrain::Water => "~",
                            Terrain::Tree => "Y",
                            Terrain::Rock => ".",
                            Terrain::Fence => "-",
                            Terrain::Wall => {
                                if hash(x, y).is_multiple_of(3) {
                                    "."
                                } else {
                                    "-"
                                }
                            }
                            Terrain::Floor => "-",
                        };
                        text(
                            detail,
                            origin[0] + (x as f32 + 0.53) * cell[0],
                            origin[1] + (y as f32 + 0.72) * cell[1],
                            (cell[1] * 0.48) as u16,
                            fg,
                        );
                        if t == Terrain::Tree {
                            text(
                                "|",
                                origin[0] + (x as f32 + 0.42) * cell[0],
                                origin[1] + (y as f32 + 0.98) * cell[1],
                                (cell[1] * 0.45) as u16,
                                shade(
                                    color(123, 96, 67),
                                    visual_light(x, y),
                                    state == Discovery::Explored,
                                ),
                            );
                        }
                    }
                    if animation && state == Discovery::Visible && t == Terrain::Water {
                        let h = hash(x, y);
                        let near = (game.player.x - x as f32 - 0.5)
                            .hypot(game.player.y - y as f32 - 0.5)
                            < 2.5;
                        let moving = (game.player.x - previous[0])
                            .hypot(game.player.y - previous[1])
                            > 0.001;
                        let ripple = (weather.rain
                            && ((time * 1.1 + (h % 17) as f64).floor() as u32)
                                .wrapping_add(h)
                                .is_multiple_of(13))
                            || (near && moving);
                        if ripple {
                            text(
                                "~",
                                origin[0] + x as f32 * cell[0] + 4.0,
                                origin[1] + (y + 1) as f32 * cell[1] - 1.0,
                                10,
                                shade(color(110, 137, 140), illumination(x, y), false),
                            );
                        }
                    }
                    if animation
                        && state == Discovery::Visible
                        && (t == Terrain::Tree
                            || (t == Terrain::Grass && hash(x, y).is_multiple_of(7)))
                    {
                        let sway = (time as f32 * 0.7 + (hash(x, y) % 9) as f32).sin();
                        let near = (game.player.x - x as f32 - 0.5)
                            .hypot(game.player.y - y as f32 - 0.5)
                            < 1.7;
                        let offset = if near
                            && (game.player.x - previous[0]).abs()
                                + (game.player.y - previous[1]).abs()
                                > 0.001
                        {
                            1.5
                        } else {
                            sway
                        };
                        text(
                            if t == Terrain::Tree { "^" } else { "'" },
                            origin[0] + x as f32 * cell[0] + 5.0 + offset,
                            origin[1] + (y + 1) as f32 * cell[1] - 6.0,
                            10,
                            shade(color(70, 95, 60), illumination(x, y), false),
                        );
                    }
                }
            }
        }
        if debug && (debug_collision || debug_fov || debug_light) {
            for y in miny..maxy {
                for x in minx..maxx {
                    let p = [
                        origin[0] + x as f32 * cell[0],
                        origin[1] + y as f32 * cell[1],
                    ];
                    if debug_collision && game.world.tile(x, y).is_some_and(|t| !t.walkable()) {
                        draw_rectangle_lines(
                            p[0],
                            p[1],
                            cell[0],
                            cell[1],
                            1.0,
                            Color::new(0.85, 0.25, 0.18, 0.65),
                        );
                    }
                    if debug_fov
                        && vision.state(x, y) == Discovery::Visible
                        && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                            .iter()
                            .any(|(dx, dy)| vision.state(x + dx, y + dy) != Discovery::Visible)
                    {
                        draw_rectangle_lines(
                            p[0],
                            p[1],
                            cell[0],
                            cell[1],
                            1.0,
                            Color::new(0.25, 0.8, 0.8, 0.8),
                        );
                    }
                    if debug_light && (debug_full || perception.state(x, y) == Discovery::Visible) {
                        let value = format!("{:02}", (illumination(x, y) * 99.0) as u8);
                        text(&value, p[0] + 1.0, p[1] + cell[1] * 0.7, 10, WHITE);
                    }
                }
            }
        }
        // Fixed-count particles are projected into world cells so unexplored areas stay hidden.
        let rain_count = weather.rain_count(time);
        for i in 0..rain_count {
            let h = hash(i as i32, 47);
            let sx = ((h % 10000) as f32 / 10000.0 * screen[0] + time as f32 * 12.0)
                .rem_euclid(screen[0].max(1.0));
            let sy = (((h / 10000) % 10000) as f32 / 10000.0 * screen[1]
                + time as f32 * (80.0 + (h % 35) as f32))
                .rem_euclid(screen[1].max(1.0));
            let wp = camera.screen_to_world([sx, sy], screen, cell);
            let (x, y) = (wp[0].floor() as i32, wp[1].floor() as i32);
            if perception.state(x, y) == Discovery::Visible
                && illumination(x, y) > 0.08
                && game.world.tile(x, y) != Some(Terrain::Floor)
            {
                draw_line(
                    sx,
                    sy,
                    sx - 1.5,
                    sy + 6.0,
                    1.0,
                    Color::new(0.48, 0.55, 0.56, 0.16),
                );
            }
        }
        if weather.fog {
            for y in miny..maxy {
                for x in minx..maxx {
                    if perception.state(x, y) != Discovery::Visible {
                        continue;
                    }
                    let terrain = game.world.tile(x, y);
                    if !matches!(terrain, Some(Terrain::Water | Terrain::Tree)) {
                        continue;
                    }
                    let light = illumination(x, y);
                    let mist = (0.5
                        + 0.5 * (time as f32 * 0.18 + x as f32 * 0.23 + y as f32 * 0.11).sin())
                        * light
                        * 0.045;
                    draw_rectangle(
                        origin[0] + x as f32 * cell[0],
                        origin[1] + y as f32 * cell[1],
                        cell[0],
                        cell[1],
                        Color::new(0.55, 0.62, 0.58, mist),
                    );
                }
            }
        }
        let p = camera.world_to_screen([game.player.x, game.player.y], screen, cell);
        let amber = color(205, 169, 112);
        let moving = (game.player.x - previous[0]).hypot(game.player.y - previous[1]) > 0.001;
        let step = if moving && (time * 5.0).sin() > 0.0 {
            1.0
        } else {
            0.0
        };
        draw_rectangle(
            p[0] - 5.0 * zoom,
            p[1] - 12.0 * zoom,
            10.0 * zoom,
            20.0 * zoom,
            color(15, 16, 14),
        );
        text(
            if game.player.facing[1] < -0.5 {
                "^"
            } else {
                "o"
            },
            p[0] - 4.0 * zoom,
            p[1] - 3.0 * zoom,
            (14.0 * zoom) as u16,
            amber,
        );
        text(
            if game.player.facing[0] < -0.2 {
                "<"
            } else if game.player.facing[0] > 0.2 {
                ">"
            } else {
                "|"
            },
            p[0] - 3.0 * zoom,
            p[1] + 5.0 * zoom,
            (14.0 * zoom) as u16,
            color(158, 139, 108),
        );
        text(
            if step > 0.0 { "/" } else { "^" },
            p[0] - 3.0 * zoom,
            p[1] + 11.0 * zoom,
            (11.0 * zoom) as u16,
            color(126, 120, 98),
        );
        let lantern_side = if game.player.facing[0] < -0.2 {
            -9.0
        } else {
            6.0
        };
        text(
            if lantern.enabled { "*" } else { "o" },
            p[0] + lantern_side * zoom,
            p[1] + 7.0 * zoom,
            (12.0 * zoom) as u16,
            if lantern.enabled {
                color(238, 175, 76)
            } else {
                color(80, 75, 64)
            },
        );
        // A nearby visible tree to the south overlaps only the lower edge of the player.
        let player_tile = [game.player.x.floor() as i32, game.player.y.floor() as i32];
        let tree_y = player_tile[1] + 1;
        for tree_x in player_tile[0] - 1..=player_tile[0] + 1 {
            if game.world.tile(tree_x, tree_y) == Some(Terrain::Tree)
                && perception.state(tree_x, tree_y) == Discovery::Visible
                && perception.state(player_tile[0], player_tile[1]) == Discovery::Visible
                && (tree_x as f32 + 0.5 - game.player.x).abs() < 0.9
            {
                text(
                    "^",
                    p[0] + 1.0 * zoom,
                    p[1] + 10.0 * zoom,
                    (9.0 * zoom) as u16,
                    shade(color(64, 95, 52), visual_light(tree_x, tree_y), false),
                );
            }
        }
        draw_rectangle(14.0, 14.0, 280.0, 52.0, Color::from_rgba(10, 15, 13, 195));
        text(
            if showcase {
                "ART SHOWCASE"
            } else {
                "THE CLEARING"
            },
            24.0,
            35.0,
            19,
            color(201, 185, 149),
        );
        text(
            if lantern.enabled {
                "L lantern on  ·  Esc pause"
            } else {
                "L lantern off  ·  Esc pause"
            },
            24.0,
            57.0,
            15,
            color(129, 139, 119),
        );
        if debug {
            let lines = format!(
                "FPS {}  {:.2} ms\nPlayer {:.2}, {:.2}\nCamera {:.2}, {:.2}\nVisible tiles {}  FOV updates {}  Lights {}  Rain {}",
                get_fps(),
                frame_dt * 1000.0,
                game.player.x,
                game.player.y,
                camera.x,
                camera.y,
                visible, vision.calculations, if lantern.enabled { 2 } else { 1 }, rain_count
            );
            draw_rectangle(14.0, 72.0, 480.0, 120.0, Color::from_rgba(0, 0, 0, 190));
            text(
                "1 full light  2 collision  3 FOV  4 light  5 density  [ ] zoom",
                24.0,
                168.0,
                13,
                WHITE,
            );
            for (i, line) in lines.lines().enumerate() {
                text(line, 24.0, 84.0 + i as f32 * 18.0, 15, WHITE);
            }
        }
        if paused {
            draw_rectangle(
                0.0,
                0.0,
                screen[0],
                screen[1],
                Color::from_rgba(0, 0, 0, 155),
            );
            let left = screen[0] / 2.0 - 170.0;
            let top = screen[1] / 2.0 - 145.0;
            text("PAUSED", left, top, 24, amber);
            text(
                "Up / Down select    Left / Right change",
                left,
                top + 25.0,
                15,
                WHITE,
            );
            let labels = [
                format!("Master volume  {:3}%", (master * 100.0).round() as u32),
                format!("Ambient volume {:3}%", (ambient * 100.0).round() as u32),
                format!("Effects volume {:3}%", (effects * 100.0).round() as u32),
                format!("Mute {}", if muted { "on" } else { "off" }),
                format!("Lighting {}", if lighting_low { "low" } else { "high" }),
                format!(
                    "Rain {}",
                    if !weather.rain {
                        "off"
                    } else if weather.reduced {
                        "low"
                    } else {
                        "high"
                    }
                ),
                format!("Fog {}", if weather.fog { "on" } else { "off" }),
                format!("Animation {}", if animation { "on" } else { "off" }),
                format!("FPS limit {fps_limit}"),
            ];
            for (i, label) in labels.iter().enumerate() {
                text(
                    if i == menu_item { ">" } else { " " },
                    left,
                    top + 55.0 + i as f32 * 22.0,
                    16,
                    amber,
                );
                text(label, left + 20.0, top + 55.0 + i as f32 * 22.0, 16, WHITE);
            }
            text(
                "Esc resume  Q quit  R rain  F fog  G quality",
                left,
                top + 275.0,
                14,
                WHITE,
            );
        }
        let frame_target = std::time::Duration::from_secs_f64(1.0 / fps_limit as f64);
        if let Some(remaining) = frame_target.checked_sub(frame_started.elapsed()) {
            std::thread::sleep(remaining);
        }
        next_frame().await;
    }
}
