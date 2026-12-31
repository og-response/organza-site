//! The widgets that move for a reason, for an Organza that has them:
//! `cargo run --release --manifest-path pictures/Cargo.toml --features motion --bin motion -- DIR`. It writes a film of each to
//! `DIR/films` and one frame of it to `DIR/img`, light and dark. What the hand does is in `acts.rs`.

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("usage: motion DIR"));
    for part in ["films", "img"] {
        std::fs::create_dir_all(dir.join(part)).expect("make the folder");
    }
    films::write_all(&dir);
}

mod films {
    use std::path::Path;

    use organza::{El, FONT_SEMIBOLD, Fit, Icon, IconId, ImageId, Ui, div, icon, icons, img, rgb, text};
    use organza_site_pictures::{act, cloth, open, play, save, tones, wanted};
    use organza_widgets::{Theme, Value, Work};

    // sample: launch-bar
    fn places(theme: &Theme, signs: &[(&str, IconId)]) -> El {
        let tile = |sign| {
            let tile = div().flex().items_center().justify_center().rounded(12.);
            tile.bg_gradient(160., rgb(0x5d78ff), rgb(0x2743d6)).child(icon(sign).size(24.).text_color(rgb(0xffffff)))
        };
        let tiles = signs.iter().map(|&(name, sign)| (name, tile(sign)));
        theme.launch_bar(tiles, |_, place| println!("open place {place}"))
    }
    // end

    // sample: opening-card
    fn story(theme: &Theme, name: &'static str, about: &'static str, cloth: ImageId) -> El {
        let picture = move |radius: f32| img(cloth).object_fit(Fit::Cover).rounded(radius);
        let card = move || {
            let name = text(name).text_size(15.).font_weight(FONT_SEMIBOLD).text_color(rgb(0xffffff));
            let name = div().absolute().left(14.).bottom(12.).child(name);
            div().relative().child(picture(16.).size_full()).child(name)
        };
        let muted = theme.muted;
        let page = move || {
            let title = text(name).text_size(24.).font_weight(FONT_SEMIBOLD);
            let words = text(about).line_height(22.).text_color(muted);
            let words = div().flex_col().gap(8.).p(14.).child(title).child(words);
            div().flex_col().p(8.).child(picture(10.).w_full().h(200.).flex_shrink_0()).child(words)
        };
        let story = theme.opening_card(name, card, page, false, move |_, open| println!("{name}: {open}"));
        story.w(150.).h(190.)
    }
    // end

    // sample: island
    fn loom(theme: &Theme, share: &Value<f32>) -> El {
        let dot = div().size(8.).rounded(4.).flex_shrink_0().bg(theme.success);
        let name = text("Loom 3").font_weight(FONT_SEMIBOLD).whitespace_nowrap();
        let face = div().flex_row().items_center().gap(10.).child(dot).child(name);

        let title = text("Loom 3 weaves Harbour").text_size(16.).font_weight(FONT_SEMIBOLD);
        let left = text("12 m of 40 m").text_color(theme.muted);
        let buttons = div().flex_row().gap(10.).child(theme.primary_button("Pause")).child(theme.button("Next cloth"));
        let more = div().w(290.).p(20.).flex_col().gap(14.);
        let more = more.child(div().flex_col().gap(2.).child(title).child(left));
        let more = more.child(theme.progress(share).w_full().access_label("Woven")).child(buttons);

        theme.island(face, more, false, |_, open| println!("open: {open}")).access_label("Loom 3")
    }
    // end

    // sample: before-after
    fn dyed(theme: &Theme, raw: ImageId, done: ImageId) -> El {
        let picture = |id| img(id).object_fit(Fit::Cover);
        theme
            .before_after(picture(raw), picture(done), 0.5, |_, at| println!("the line is at {at:.2}"))
            .access_label("The cloth before and after it was dyed")
            .w(420.)
            .h(230.)
    }
    // end

    // sample: wheel-picker
    fn alarm(theme: &Theme) -> El {
        let hours: Vec<String> = (0..24).map(|hour| format!("{hour:02}")).collect();
        let minutes: Vec<String> = (0..12).map(|step| format!("{:02}", step * 5)).collect();
        let drum = |options: &[String], chosen: usize, name: &'static str| {
            let options: Vec<&str> = options.iter().map(String::as_str).collect();
            let drum = theme.wheel_picker(&options, chosen, move |_, to| println!("{name}: option {to}"));
            drum.access_label(name).w(72.)
        };
        theme.card().flex_row().child(drum(&hours, 7, "Hour")).child(drum(&minutes, 6, "Minute"))
    }
    // end

    // sample: work-button
    fn publish(theme: &Theme, work: &Value<Work>) -> El {
        let begins = work.clone();
        theme.work_button(["Publish", "Publishing", "Published", "Try again"], work, move |ui, _| {
            // Send it from here, and set `Work::Done` or `Work::Failed` when the answer is there.
            begins.set(ui, Work::Busy);
        })
    }
    // end

    // sample: hold-button
    fn old_patterns(theme: &Theme, files: &Value<f64>) -> El {
        let number = theme.rolling_number(files, |n| format!("{n:.0} files"));
        let files = files.clone();
        let delete = theme.hold_button("Hold to delete", move |ui, _| files.set(ui, 0.));
        let title = text("Old patterns").font_weight(FONT_SEMIBOLD).text_color(theme.text);
        let words = div().flex_1().flex_col().gap(2.).child(title).child(number.text_color(theme.muted));
        theme.card().flex_row().items_center().gap(24.).child(words).child(delete)
    }
    // end

    // sample: busy-card
    fn dyes(theme: &Theme, busy: &Value<bool>) -> El {
        // Set `busy` to true when the work begins, and to false when it is done.
        let title = text("Vat 2: Beetroot").font_weight(FONT_SEMIBOLD).text_color(theme.text);
        let words = text("The cloth takes the colour").text_color(theme.muted);
        theme.busy_card(div().flex_col().gap(4.).child(title).child(words), busy)
    }
    // end

    // sample: endless-row
    fn cloths(theme: &Theme) -> El {
        let names = ["Linen", "Organza", "Damask", "Velvet"];
        let names = names.map(|name| {
            let name = text(name).text_size(20.).font_weight(FONT_SEMIBOLD).text_color(theme.muted);
            div().w(92.).flex_row().justify_center().child(name)
        });
        // 40 px a second, to the left.
        theme.endless_row(names, 40.)
    }
    // end

    // sample: confetti
    fn finished(theme: &Theme) -> El {
        let bursts = Value::new(0);
        let next = bursts.clone();
        let cut = theme.primary_button("Cut the last thread");
        let cut = cut.on_click(move |ui, _| next.set(ui, next.get() + 1));
        let page = div().size_full().flex_col().items_center().justify_center().child(cut);
        theme.confetti(page, &bursts)
    }
    // end

    /// What the app itself sets, by the numbers in the steps.
    struct App {
        work: Value<Work>,
        busy: Value<bool>,
        files: Value<f64>,
        share: Value<f32>,
    }

    /// The names of three cloths, what the page says of each, the colours of warp and weft, and where the folds are.
    const STORIES: [(&str, &str, u32, u32, f32); 3] = [
        ("Honey", "Amber and pale gold. One side of each fold is lighter than the other.", 0xb86a00, 0xffd978, 2.7),
        ("Moss", "A dark green warp, and a weft of the first leaves in April.", 0x0f4034, 0xb7d96b, 5.1),
        ("Harbour", "Deep water below and the light of the morning on it.", 0x0f3d5c, 0x8fe3e0, 6.6),
    ];

    fn signs(ui: &mut Ui) -> Vec<(&'static str, IconId)> {
        let signs = [
            ("Patterns", icons::FOLDER),
            ("Orders", icons::MAIL),
            ("Kept", icons::HEART),
            ("Search", icons::SEARCH),
            ("Shifts", icons::CLOCK),
            ("Looms", icons::BOLT),
        ];
        signs.map(|(name, sign)| (name, ui.add_icon(Icon::from_svg(sign).expect("a valid icon")))).to_vec()
    }

    pub fn write_all(dir: &Path) {
        for (tone, theme) in tones() {
            let t = &theme;
            type Make<'a> = &'a dyn Fn(&mut Ui, &App) -> El;
            let write = |name: &str, size: (f64, f64), make: Make| {
                let name_tone = format!("{name}-{tone}");
                if !wanted(&name_tone) {
                    return;
                }
                let app = App {
                    work: Value::new(Work::Idle),
                    busy: Value::new(false),
                    files: Value::new(212.),
                    share: Value::new(0.3),
                };
                let mut window = open(size, t.background, |ui| {
                    let el = make(ui, &app);
                    ui.append(ui.root(), el);
                    Box::new(())
                });
                let steps = act(name).expect("it moves");
                if !steps.contains(&"still") {
                    save(&mut window, &dir.join("img"), &name_tone, size, None);
                }
                play(window, dir, &name_tone, size, steps, |ui, to| {
                    app.work.set(ui, [Work::Idle, Work::Done, Work::Failed][to as usize]);
                    app.busy.set(ui, to == 1.);
                    app.files.set(ui, 212.);
                });
            };
            let middle = |el: El| div().size_full().flex_col().items_center().justify_center().child(el);
            write("launch-bar", (480., 230.), &|ui, _| middle(places(t, &signs(ui))).pt(70.));
            write("opening-card", (560., 400.), &|ui, _| {
                let stories = STORIES.map(|(name, about, warp, weft, seed)| {
                    let cloth = ui.add_image(cloth(warp, weft, seed));
                    story(t, name, about, cloth)
                });
                middle(div().flex_row().gap(16.).children(stories))
            });
            write("island", (480., 240.), &|_, app| div().size_full().flex_col().pt(24.).child(loom(t, &app.share)));
            write("before-after", (520., 290.), &|ui, _| {
                let raw = ui.add_image(cloth(0xa79f90, 0xe9e3d6, 6.6));
                let done = ui.add_image(cloth(0x2743d6, 0xf5ae0a, 6.6));
                middle(dyed(t, raw, done))
            });
            write("wheel-picker", (400., 280.), &|_, _| middle(alarm(t)));
            write("work-button", (400., 170.), &|_, app| middle(publish(t, &app.work)));
            write("hold-button", (460., 170.), &|_, app| middle(old_patterns(t, &app.files)));
            write("busy-card", (400., 190.), &|_, app| middle(dyes(t, &app.busy).w(280.)));
            write("endless-row", (400., 110.), &|_, _| div().size_full().flex_col().justify_center().child(cloths(t)));
            write("confetti", (480., 280.), &|_, _| finished(t));
        }
    }
}
