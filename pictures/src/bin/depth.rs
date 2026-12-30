//! The films of what stands in depth, for an Organza that has it:
//! `cargo run --release --manifest-path pictures/Cargo.toml --features depth --bin depth -- DIR`. It writes the films to
//! `DIR/films` and one frame of each to `DIR/img`, light and dark.

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("usage: depth DIR"));
    for part in ["films", "img"] {
        std::fs::create_dir_all(dir.join(part)).expect("make the folder");
    }
    films::write_all(&dir);
}

mod films {
    use std::f32::consts::{PI, TAU};
    use std::path::Path;
    use std::time::Duration;

    use organza::{El, FONT_SEMIBOLD, Image, ImageId, Point, Pose, Slot, Timing, Ui, div, img, point, rgb, size, text};
    use organza_site_pictures::{film, go, open, press, stage, tones};
    use organza_widgets::{Theme, Value};

    // sample: card-ring
    fn ring(theme: &Theme, cloths: &[(&str, ImageId)], front: &Value<usize>) -> El {
        let cards = cloths.iter().map(|&(name, cloth)| (name, swatch(name, cloth)));
        theme.card_ring(cards, size(150., 190.), front, |_, card| println!("card {card}")).access_label("Cloths")
    }

    /// A picture with its name on it.
    fn swatch(name: &str, cloth: ImageId) -> El {
        let name = text(name).text_size(15.).font_weight(FONT_SEMIBOLD).text_color(rgb(0xffffff));
        div()
            .relative()
            .child(img(cloth).size_full().rounded(16.))
            .child(div().absolute().left(14.).bottom(12.).child(name))
    }
    // end

    // sample: card-flow
    fn flow(theme: &Theme, cloths: &[(&str, ImageId)], front: &Value<usize>) -> El {
        let cards = cloths.iter().map(|&(name, cloth)| (name, swatch(name, cloth)));
        theme.card_flow(cards, size(170., 210.), front, |_, card| println!("card {card}")).access_label("Cloths")
    }
    // end

    // sample: card-pile
    fn pile(theme: &Theme, cloths: &[(&str, ImageId)], top: &Value<usize>) -> El {
        let cards = cloths.iter().map(|&(name, cloth)| (name, swatch(name, cloth)));
        theme.card_pile(cards, size(170., 210.), top, |_, card| println!("card {card}")).access_label("Cloths")
    }
    // end

    // sample: tilt-card
    fn ticket(theme: &Theme) -> El {
        let line = |words: &str| text(words).text_size(14.).text_color(rgb(0xffffff).opacity(0.8));
        let words = div()
            .size_full()
            .p(22.)
            .flex_col()
            .gap(4.)
            .child(line("Weaving mill"))
            .child(div().flex_1())
            .child(text("One day at the loom").text_size(24.).font_weight(FONT_SEMIBOLD).text_color(rgb(0xffffff)))
            .child(line("14 January, 10:00"));
        theme.tilt_card(words.bg_gradient(140., rgb(0x3d5bff), rgb(0x16235f))).w(300.).h(180.)
    }
    // end

    // sample: flip-card
    fn word(theme: &Theme, turned: &Value<bool>) -> El {
        let side = |big: &str, small: &str| {
            let big = text(big).text_size(30.).font_weight(FONT_SEMIBOLD);
            div().size_full().p(20.).flex_col().justify_end().gap(4.).child(big).child(text(small).text_size(14.))
        };
        let front = side("la trame", "Press to turn it over").bg(rgb(0xffc23d)).text_color(rgb(0x16235f));
        let back = side("the weft", "noun, feminine").bg(rgb(0x2743d6)).text_color(rgb(0xffffff));
        theme.flip_card(front, back, turned, |_, on| println!("turned: {on}")).access_label("la trame").w(210.).h(230.)
    }
    // end

    // sample: raised-button
    fn begin(theme: &Theme) -> El {
        theme.raised_button("Start the loom").on_click(|_, _| println!("start"))
    }
    // end

    // sample: loading-screen
    fn cover(theme: &Theme, share: &Value<f32>) -> El {
        // Later, as the files come: `share.set(ui, 0.4)`. At 1 it opens like a blind.
        theme.loading_screen("Winding the threads", share, |_| println!("open"))
    }
    // end

    // sample: depth
    fn door() -> El {
        let open = Pose { turn_y: -50., eye: 800., ..Pose::FLAT };
        let words = text("Point at me").text_size(18.).font_weight(FONT_SEMIBOLD).text_color(rgb(0xffffff));
        let door = div().w(170.).h(210.).p(18.).rounded(12.).bg(rgb(0x2743d6)).child(words);
        door.hover_pose(open).transition(Timing::spring(Duration::from_millis(500), 0.2))
    }
    // end

    /// The names of the cloths, the colours of their warp and weft, and where their folds are.
    const CLOTHS: [(&str, u32, u32, f32); 6] = [
        ("Shot blue", 0x2743d6, 0xf5ae0a, 0.2),
        ("Night", 0x0c1338, 0x6f86ff, 1.4),
        ("Honey", 0xb86a00, 0xffd978, 2.7),
        ("Beetroot", 0x5a0f3c, 0xff6f91, 3.9),
        ("Moss", 0x0f4034, 0xb7d96b, 5.1),
        ("Harbour", 0x0f3d5c, 0x8fe3e0, 6.6),
    ];

    /// A cloth of two colours in folds, thread by thread.
    fn cloth(warp: u32, weft: u32, seed: f32) -> Image {
        const SIZE: (u32, u32) = (420, 520);
        let parts = |color: u32| [16, 8, 0].map(|by| (color >> by & 0xff) as f32);
        let (warp, weft) = (parts(warp), parts(weft));
        let mut pixels = Vec::with_capacity((SIZE.0 * SIZE.1 * 4) as usize);
        for y in 0..SIZE.1 {
            for x in 0..SIZE.0 {
                let (u, v) = (x as f32 / SIZE.0 as f32, y as f32 / SIZE.1 as f32);
                let bend = (v * 2.3 + seed).sin() * 0.16 + (v * 5.1 + seed * 2.).sin() * 0.04;
                let fold = ((u + bend) * TAU * (2.4 + 0.5 * seed.sin()) + v * 1.7 + seed * 3.).sin();
                let ripple = ((u + bend) * 23. + v * 6. + seed).sin() * 0.3;
                // One side of a fold shows the warp and the other the weft, and its ridge catches the light.
                let turn = (0.5 + 0.5 * (fold + ripple)).clamp(0., 1.);
                let light = 0.66 + 0.34 * turn + 0.2 * (1. - (turn - 0.8).abs() * 5.).max(0.).powi(2);
                let thread = if (x / 2 + y / 2) % 2 == 0 { 1.035 } else { 0.965 };
                // Darker at the foot, where the name stands.
                let foot = 1. - 0.55 * ((v - 0.6) / 0.4).clamp(0., 1.);
                let at = turn * turn * (3. - 2. * turn);
                for i in 0..3 {
                    let color = warp[i] + (weft[i] - warp[i]) * at;
                    pixels.push((color * light * thread * foot).clamp(0., 255.) as u8);
                }
                pixels.push(255);
            }
        }
        Image::new(SIZE.0, SIZE.1, pixels).expect("as many pixels as the size says")
    }

    const SIZE: (f64, f64) = (560., 320.);

    pub fn write_all(dir: &Path) {
        for (tone, theme) in tones() {
            let t = &theme;
            let named = |name: &str| format!("{name}-{tone}");
            let cloths = |ui: &mut Ui| {
                CLOTHS.map(|(name, warp, weft, seed)| (name, ui.add_image(cloth(warp, weft, seed)))).to_vec()
            };
            type Gallery = fn(&Theme, &[(&str, ImageId)], &Value<usize>) -> El;
            let galleries: [(&str, Gallery, &[usize]); 3] = [
                ("card-ring", ring, &[0, 1, 2, 3, 4, 5, 0]),
                ("card-flow", flow, &[2, 3, 4, 5, 2]),
                ("card-pile", pile, &[0, 1, 2, 3, 4, 5, 0]),
            ];
            for (name, make, stops) in galleries {
                let front = Value::new(stops[0]);
                let app = open(SIZE, t.background, |ui| {
                    let cloths = cloths(ui);
                    let cards = make(t, &cloths, &front);
                    ui.append(ui.root(), div().size_full().flex_col().justify_center().child(cards.w_full()));
                    Box::new(())
                });
                let mut at = 0;
                film(app, dir, &named(name), SIZE, (stops.len() as f32 * 0.95, 0.), |ui, now| {
                    let next = ((now - 0.35) / 0.95).max(-1.) as i32 + 1;
                    let next = if now < 0.35 { 0 } else { (next as usize).min(stops.len() - 1) };
                    if next != at {
                        at = next;
                        front.set(ui, stops[at]);
                    }
                    None
                });
            }

            let slot = Slot::default();
            let app = open(SIZE, t.background, |ui| {
                stage(ui, ticket(t).slot(&slot));
                Box::new(())
            });
            film(app, dir, &named("tilt-card"), SIZE, (6., 1.4), |ui, now| {
                let b = ui.bounds(slot.get().expect("on the page")).expect("laid out");
                let c = b.center();
                // In from the corner, round the card, and out again.
                let away = point(520., 300.);
                let on = ((now / 0.8).min((5.4 - now) / 0.8)).clamp(0., 1.);
                let on = on * on * (3. - 2. * on);
                let turn = 0.7 + (now - 0.8).max(0.) / 3.8 * TAU;
                let round = point(c.x + turn.cos() * b.w * 0.42, c.y + turn.sin() * b.h * 0.36);
                go(ui, point(away.x + (round.x - away.x) * on, away.y + (round.y - away.y) * on))
            });

            let turned = Value::new(false);
            let app = open(SIZE, t.background, |ui| {
                stage(ui, word(t, &turned));
                Box::new(())
            });
            film(app, dir, &named("flip-card"), SIZE, (4.4, 0.92), |ui, now| {
                turned.set(ui, (0.6..2.6).contains(&now));
                None
            });

            let slot = Slot::default();
            let app = open((560., 220.), t.background, |ui| {
                stage(ui, begin(t).slot(&slot));
                Box::new(())
            });
            film(app, dir, &named("raised-button"), (560., 220.), (3.4, 1.12), |ui, now| {
                let to = ui.bounds(slot.get().expect("on the page")).expect("laid out").center();
                let away = point(470., 200.);
                let on = ((now / 0.8).min((3.2 - now) / 0.8)).clamp(0., 1.);
                let on = on * on * (3. - 2. * on);
                let pos = point(away.x + (to.x + 20. - away.x) * on, away.y + (to.y + 4. - away.y) * on);
                go(ui, pos);
                for (down, up) in [(1., 1.25), (1.7, 1.95)] {
                    press(ui, pos, now, down, up);
                }
                Some(pos)
            });

            let share = Value::new(0.);
            let app = open(SIZE, t.background, |ui| {
                let cloths = cloths(ui);
                let cards = flow(t, &cloths, &Value::new(2));
                let page = div().size_full().flex_col().justify_center().child(cards.w_full());
                ui.append(ui.root(), div().size_full().relative().child(page).child(cover(t, &share)));
                Box::new(())
            });
            film(app, dir, &named("loading-screen"), SIZE, (5., 1.9), |ui, now| {
                let done = (now / 2.8).clamp(0., 1.);
                share.set(ui, 0.5 - 0.5 * (done * PI).cos());
                None
            });

            let slot = Slot::default();
            let app = open(SIZE, t.background, |ui| {
                stage(ui, door().slot(&slot));
                Box::new(())
            });
            film(app, dir, &named("depth"), SIZE, (4., 1.9), |ui, now| {
                let to: Point = ui.bounds(slot.get().expect("on the page")).expect("laid out").center();
                let away = point(500., 290.);
                let on = ((now / 0.9).min((3.2 - now) / 0.9)).clamp(0., 1.);
                let on = on * on * (3. - 2. * on);
                go(ui, point(away.x + (to.x - away.x) * on, away.y + (to.y - away.y) * on))
            });
        }
    }
}
