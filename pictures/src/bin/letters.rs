//! The films of texts that move, of effects at the pointer and of frosted glass, for an Organza that has them:
//! `cargo run --release --manifest-path pictures/Cargo.toml --features letters --bin letters -- DIR`. It writes the films
//! to `DIR/films` and one frame of each to `DIR/img`, light and dark.

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("usage: letters DIR"));
    for part in ["films", "img"] {
        std::fs::create_dir_all(dir.join(part)).expect("make the folder");
    }
    films::write_all(&dir);
}

mod films {
    use std::path::Path;

    use organza::{El, FONT_BOLD, FONT_SEMIBOLD, NodeId, Point, Slot, Ui, div, point, rgb, text};
    use organza_site_pictures::{film, go, open, press, save, stage, tones};
    use organza_widgets::{Reveal, Theme, Value};

    // sample: moving-text
    fn greeting(theme: &Theme, state: &Value<String>, answer: &Value<String>) -> El {
        let title = theme.reveal_text("Good morning, Ada", Reveal::Rise).text_size(40.).font_weight(FONT_BOLD);
        // Later: `state.set(ui, "Loom is ready".into())`, and `answer` with all that has come so far.
        let state = theme.decode_text(state).text_size(17.).font_weight(FONT_SEMIBOLD);
        let answer = theme.stream_text(answer).text_size(16.).line_height(25.);
        div()
            .w_full()
            .flex_col()
            .gap(16.)
            .text_color(theme.text)
            .child(title)
            .child(state)
            .child(div().h(75.).child(answer))
            .child(theme.shimmer_text("Winding the threads…").text_size(15.))
    }
    // end

    // sample: morph-code
    fn lesson(theme: &Theme, code: &Value<String>) -> El {
        // Later: `code.set(ui, next_version)`.
        theme.morph_code("rust", code).text_size(15.).line_height(25.).w_full()
    }
    // end

    // sample: lens-text
    fn lens(theme: &Theme) -> El {
        theme.lens_text("Point at me").text_size(54.).font_weight(FONT_BOLD).text_color(theme.text)
    }
    // end

    // sample: pointer-effects
    fn plans(theme: &Theme) -> El {
        let card = |name: &str, about: &str| {
            let name = text(name).text_size(17.).font_weight(FONT_SEMIBOLD).text_color(theme.text);
            let about = text(about).text_size(14.).line_height(20.).text_color(theme.muted);
            theme.spotlight_card(div().flex_col().gap(6.).child(name).child(about)).flex_1().min_w_0().h(118.)
        };
        let cards = div()
            .w_full()
            .flex_row()
            .gap(16.)
            .child(card("Light", "It follows the pointer over a card and its border."))
            .child(card("Ring", "It frames each button that the pointer comes to."));
        let start = theme.magnetic(theme.primary_button("Get started").on_click(|_, _| println!("start")));
        let page =
            div().size_full().flex_col().items_start().justify_center().gap(26.).p(36.).child(cards).child(start);
        // These three draw over the page, and take no press from it.
        theme.pointer_ring(theme.click_sparks(theme.pointer_trail(page)))
    }
    // end

    // sample: frosted-glass
    fn header(theme: &Theme, title: &str) -> El {
        let title = text(title).text_size(17.).font_weight(FONT_SEMIBOLD).text_color(theme.text);
        // Put it on the page after the list that goes under it.
        div()
            .absolute()
            .top(0.)
            .left(0.)
            .w_full()
            .h(54.)
            .px(18.)
            .flex_row()
            .items_center()
            .bg(theme.surface.opacity(0.55))
            .backdrop_blur(14.)
            .child(title)
    }
    // end

    // sample: gradient-text
    fn heading(theme: &Theme) -> El {
        let words = text("Shot through").text_size(48.).font_weight(FONT_BOLD);
        // In a column a text is as wide as the column, and `items_start` makes it as wide as its words.
        div().flex_col().items_start().child(words.text_gradient(90., theme.accent, rgb(0xe0457b)))
    }
    // end

    const SIZE: (f64, f64) = (560., 320.);
    const ANSWER: &str = "Each new word comes into focus as the model writes it, so a long answer reads calmly instead \
                          of jumping on the page in lumps.";
    const CODE: [&str; 3] = [
        "fn greet() {\n    println!(\"Hello\");\n}\n",
        "fn greet(name: &str) {\n    println!(\"Hello, {name}\");\n}\n",
        "fn greet(names: &[&str]) {\n    for name in names {\n        println!(\"Hello, {name}\");\n    }\n}\n",
    ];

    fn place(ui: &Ui, slot: &Slot, x: f32, y: f32) -> Point {
        let b = ui.bounds(slot.get().expect("on the page")).expect("laid out");
        point(b.x + b.w * x, b.y + b.h * y)
    }

    /// Where the pointer is `now`, on its way through `stops`: the second it is at each, and the place.
    fn way(stops: &[(f32, Point)], now: f32) -> Point {
        let next = stops.iter().position(|stop| stop.0 > now).unwrap_or(stops.len() - 1).max(1);
        let ((from, a), (to, b)) = (stops[next - 1], stops[next]);
        let t = ((now - from) / (to - from)).clamp(0., 1.);
        let t = t * t * (3. - 2. * t);
        point(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
    }

    pub fn write_all(dir: &Path) {
        for (tone, theme) in tones() {
            let t = &theme;
            let named = |name: &str| format!("{name}-{tone}");

            let (state, answer) = (Value::new("Looking for the loom".to_string()), Value::new(String::new()));
            let app = open(SIZE, t.background, |ui| {
                let page = greeting(t, &state, &answer);
                ui.append(ui.root(), div().size_full().p(40.).flex_col().justify_center().child(page));
                Box::new(())
            });
            let mut is_ready = false;
            film(app, dir, &named("moving-text"), SIZE, (6., 1.8), |ui, now| {
                if now > 1.5 && !is_ready {
                    is_ready = true;
                    state.set(ui, "The loom is ready".into());
                }
                let count = ANSWER.len().min(((now - 0.9).max(0.) * 42.) as usize / 7 * 7);
                if answer.get().len() != count {
                    answer.set(ui, ANSWER[..count].into());
                }
                None
            });

            let code = Value::new(CODE[0].to_string());
            let app = open((560., 240.), t.background, |ui| {
                let card = t.card().w(440.).h(180.).p(24.).child(lesson(t, &code));
                stage(ui, card);
                Box::new(())
            });
            let mut at = 0;
            film(app, dir, &named("morph-code"), (560., 240.), (5.6, 1.05), |ui, now| {
                let next = [0.7, 2.3, 4.2].iter().filter(|&&then| now >= then).count();
                if next != at {
                    at = next;
                    code.set(ui, CODE[next % 3].into());
                }
                None
            });

            let slot = Slot::default();
            let app = open((560., 200.), t.background, |ui| {
                stage(ui, lens(t).slot(&slot));
                Box::new(())
            });
            film(app, dir, &named("lens-text"), (560., 200.), (4.4, 1.7), |ui, now| {
                let (left, right) = (place(ui, &slot, 0.04, 0.6), place(ui, &slot, 0.96, 0.5));
                let away = point(500., 185.);
                go(ui, way(&[(0.2, away), (1., left), (2.4, right), (3.2, left), (4.2, away)], now))
            });

            let mut button: Option<NodeId> = None;
            let app = open(SIZE, t.background, |ui| {
                ui.append(ui.root(), div().size_full().child(plans(t)));
                Box::new(())
            });
            film(app, dir, &named("pointer-effects"), SIZE, (6.4, 3.75), |ui, now| {
                let found = *button.get_or_insert_with(|| {
                    let nodes = ui.access_tree();
                    nodes.into_iter().find(|n| n.role == organza::Role::Button).expect("the button").id
                });
                let b = ui.bounds(found).expect("laid out");
                let on = |x: f32, y: f32| point(b.x + b.w * x, b.y + b.h * y);
                let away = point(530., 300.);
                let stops = [
                    (0.2, away),
                    (1.1, point(410., 110.)),
                    (1.9, point(180., 140.)),
                    (2.6, point(90., 90.)),
                    (3.4, on(0.7, 0.6)),
                    (4.4, on(0.35, 0.4)),
                    (5.2, point(330., 230.)),
                    (6.2, away),
                ];
                let pos = way(&stops, now);
                go(ui, pos);
                press(ui, pos, now, 3.6, 3.7);
                press(ui, pos, now, 4.5, 4.6);
                Some(pos)
            });

            let slot = Slot::default();
            let frame = (400., 250.);
            let app = open(SIZE, t.background, |ui| {
                let colours = [0x2743d6, 0xf5ae0a, 0xd9364f, 0x1f9d6b, 0x7a4fd0, 0x17a2b8];
                let names = ["Shot blue", "Honey", "Beetroot", "Moss", "Violet", "Harbour"];
                let rows = (0..18).map(|i| {
                    let name = text(names[i % 6]).text_size(15.).font_weight(FONT_SEMIBOLD).text_color(rgb(0xffffff));
                    let row = div().h(46.).flex_shrink_0().px(16.).rounded(8.).bg(rgb(colours[i % 6]));
                    row.flex_row().items_center().child(name)
                });
                let list = div().absolute().left(0.).top(0.).size_full().overflow_y_scroll().flex_col().gap(8.);
                let list = list.px(14.).pt(66.).pb(14.).children(rows).slot(&slot);
                let window = div().relative().w(frame.0).h(frame.1).overflow_hidden().bg(t.surface);
                stage(ui, window.border(1.).border_color(t.border).child(list).child(header(t, "Cloths")));
                Box::new(())
            });
            film(app, dir, &named("frosted-glass"), SIZE, (5., 1.2), |ui, now| {
                let share = 0.5 - 0.5 * (now / 5. * std::f32::consts::TAU).cos();
                ui.scroll_to(slot.get().expect("on the page"), share * 324.);
                None
            });

            let size = (440., 150.);
            let mut app = open(size, t.background, |ui| {
                stage(ui, heading(t));
                Box::new(())
            });
            save(&mut app, &dir.join("img"), &named("gradient-text"), size, None);
        }
    }
}
