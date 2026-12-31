//! The widgets for every day, for an Organza that has them:
//! `cargo run --release --manifest-path pictures/Cargo.toml --features everyday --bin everyday -- DIR`. It writes a film of
//! each to `DIR/films` and one frame of it to `DIR/img`, light and dark. What the hand does is in `acts.rs`.

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("usage: everyday DIR"));
    for part in ["films", "img"] {
        std::fs::create_dir_all(dir.join(part)).expect("make the folder");
    }
    films::write_all(&dir);
}

mod films {
    use std::path::{Path, PathBuf};

    use organza::{El, FONT_SEMIBOLD, Ui, View, div, rgb, text};
    use organza_site_pictures::{act, dark, light, open, play, tones, wanted};
    use organza_widgets::{
        BoardCard, BoardOptions, CalendarOptions, Date, FileAct, FileDropOptions, FileRowOptions, FileState,
        RangeOptions, Theme, TimelineItem, Value,
    };

    // sample: sortable
    fn steps(theme: &Theme) -> El {
        let steps = ["Set up the loom", "Dye the thread", "Weave the cloth", "Wash and press it"];
        let items = steps.map(|name| BoardCard::new(name, text(name)));
        // The place in `steps` of each row, from the top. Keep it when a row has moved.
        let order = vec![0, 1, 2, 3];
        theme.sortable(items, order, &BoardOptions::default(), |_, order| println!("{order:?}"))
    }
    // end

    // sample: date-range
    fn stay(theme: &Theme, today: Date) -> El {
        // A stay cannot begin before today.
        let empty = "From one day to another".into();
        let options = CalendarOptions { today: Some(today), first: Some(today), empty, ..Default::default() };
        theme.date_range_picker(None, &options, |_, (first, last)| {
            println!("from {first:?} to {last:?}");
        })
    }
    // end

    // sample: range-slider
    fn price(theme: &Theme, range: &Value<(f32, f32)>) -> El {
        // How many cloths there are at each price, from left to right.
        let cloths = [1., 3., 6., 10., 15., 21., 26., 24., 19., 15., 11., 9., 7., 4., 3., 2., 2., 1.];
        let options = RangeOptions { bars: cloths.to_vec(), step: 0.025, ..Default::default() };
        let words = |at: f32| format!("{:.0} €", at * 400.);
        theme.range_slider(range, &options, words, |_, (from, to)| println!("{from} to {to}"))
    }
    // end

    // sample: file-drop
    fn patterns(theme: &Theme, on_files: impl FnMut(&mut Ui, Vec<PathBuf>) + 'static) -> El {
        let options = FileDropOptions {
            title: "Drop your patterns here".into(),
            words: "PNG or JPG, or press to choose".into(),
            extensions: vec!["png".into(), "jpg".into()],
            kind: "Pictures".into(),
            ..Default::default()
        };
        theme.file_drop(&options, on_files)
    }
    // end

    // sample: file-row
    fn sent(theme: &Theme, name: &str, bytes: u64, state: &Value<FileState>) -> El {
        // Set `state` as the file goes: Waiting, Sending(0.4), Done, or Failed with what went wrong.
        let again = state.clone();
        theme.file_row(name, bytes, state, &FileRowOptions::default(), move |ui, act| match act {
            FileAct::Again => again.set(ui, FileState::Sending(0.)),
            FileAct::Remove => println!("take it from the list"),
        })
    }
    // end

    // sample: timeline
    fn order(theme: &Theme, now: &Value<usize>) -> El {
        let items = [
            TimelineItem::new("Ordered").time("Mon 9:12").words("Organza, 12 m, shot blue"),
            TimelineItem::new("On the loom").time("Tue 14:20").words("Loom 4, with a gold weft"),
            TimelineItem::new("Washed and pressed").time("Thu 11:05"),
            TimelineItem::new("At your door").time("Friday").words("Between 9 and 12"),
        ];
        theme.timeline(items, now)
    }
    // end

    // sample: dark-switch
    fn shop(is_dark: bool) -> El {
        // The page is drawn anew in the theme that its state asks for.
        let page = View::new(is_dark, |&is_dark, view| {
            let theme = if is_dark { dark() } else { light() };
            let turn = view.on_value(|state, is_dark| *state = is_dark);
            let head = div().flex_row().items_center().justify_between();
            let head = head.child(title(&theme)).child(theme.dark_switch("Dark theme", is_dark, turn));
            div().size_full().p(28.).flex_col().gap(20.).bg(theme.background).child(head).child(cloths(&theme))
        });
        page.el()
    }
    // end

    fn title(theme: &Theme) -> El {
        text("Cloths of the week").text_size(24.).font_weight(FONT_SEMIBOLD).text_color(theme.text)
    }

    /// Three cards with a cloth on each, and what one does with them.
    fn cloths(theme: &Theme) -> El {
        let cloths = [("Harbour", "Linen", 0x2b7a9b), ("Saffron", "Silk", 0xe08a1e), ("Moss", "Wool", 0x5c8f4a)];
        let cards = cloths.map(|(name, kind, color)| {
            let words = text(kind).text_size(13.).text_color(theme.muted);
            let words = div().px(12.).pb(12.).flex_col().child(text(name).font_weight(FONT_SEMIBOLD)).child(words);
            let cloth = div().p(6.).child(div().h(96.).rounded(8.).bg(rgb(color)));
            let card = div().flex_1().flex_col().gap(4.).rounded(12.).border(1.).border_color(theme.border);
            card.bg(theme.surface).text_color(theme.text).child(cloth).child(words)
        });
        let buttons = div().flex_row().gap(10.).child(theme.primary_button("Order")).child(theme.button("Ask Ada"));
        div().flex_col().gap(18.).child(div().flex_row().gap(14.).children(cards)).child(buttons)
    }

    /// A file that came, with its size, for the film of the place for files.
    type Came = Vec<(String, u64, FileState)>;

    fn came(theme: &Theme) -> (El, View<Came>) {
        let theme = theme.clone();
        let view = View::new(Came::new(), move |files, view| {
            let zone = patterns(
                &theme,
                view.on_value(|files: &mut Came, paths: Vec<PathBuf>| {
                    let name = |path: &PathBuf| path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                    let sizes = [1_240_000, 684_000];
                    let new = paths.iter().zip(sizes).map(|(path, size)| (name(path), size, FileState::Sending(0.)));
                    *files = new.collect();
                }),
            );
            let rows = files.iter().map(|(name, size, state)| {
                theme.file_row(name, *size, state.clone(), &FileRowOptions::default(), |_, _| {}).key(name)
            });
            div().w_full().flex_col().gap(10.).child(zone).children(rows)
        });
        (view.el(), view)
    }

    pub fn write_all(dir: &Path) {
        let today = Date::new(2027, 1, 6).expect("a day of the calendar");
        for (tone, theme) in tones() {
            let t = &theme;
            type Set = Box<dyn FnMut(&mut Ui, f32)>;
            let write = |name: &str, size: (f64, f64), make: &dyn Fn() -> (El, Set)| {
                let name_tone = format!("{name}-{tone}");
                if !wanted(&name_tone) {
                    return;
                }
                let (el, mut set) = make();
                let window = open(size, t.background, |ui| {
                    let page = div().size_full().flex_col().text_color(t.text).child(el);
                    ui.append(ui.root(), page);
                    Box::new(())
                });
                play(window, dir, &name_tone, size, act(name).expect("it moves"), |ui, to| set(ui, to));
            };
            let still = || -> Set { Box::new(|_, _| {}) };
            let middle = |el: El| div().size_full().flex_col().items_center().justify_center().child(el);
            write("sortable", (460., 320.), &|| (middle(steps(t).w(320.)), still()));
            write("date-range", (460., 430.), &|| {
                let field = stay(t, today).w(300.);
                (div().size_full().flex_col().items_center().pt(24.).child(field), still())
            });
            write("range-slider", (480., 240.), &|| (middle(price(t, &Value::new((0.2, 0.7))).w(380.)), still()));
            write("file-drop", (480., 370.), &|| {
                let (el, view) = came(t);
                let set = move |ui: &mut Ui, to: f32| {
                    view.update(ui, |files| {
                        for (i, (_, _, state)) in files.iter_mut().enumerate() {
                            // The smaller one is there first.
                            let share = to * (1. + 0.6 * i as f32);
                            *state = if share < 1. { FileState::Sending(share) } else { FileState::Done };
                        }
                    });
                };
                (div().size_full().px(50.).pt(26.).child(el), Box::new(set))
            });
            write("file-row", (480., 290.), &|| {
                let states = [FileState::Done, FileState::Sending(0.4), FileState::Failed("No connection".into())];
                let states = states.map(Value::new);
                let files = [("Moss.png", 1_240_000), ("Night market.jpg", 3_610_000), ("Saffron.png", 684_000)];
                let rows = files.iter().zip(&states).map(|(&(name, bytes), state)| sent(t, name, bytes, state));
                let rows = div().w(380.).flex_col().gap(10.).children(rows.collect::<Vec<_>>());
                // First the second file goes, then the third one, once somebody has asked for that.
                let set = move |ui: &mut Ui, to: f32| {
                    let next = usize::from(matches!(states[1].get(), FileState::Done)) + 1;
                    let share = if next == 1 { 0.4 + 0.6 * to } else { to };
                    states[next].set(ui, if to < 1. { FileState::Sending(share) } else { FileState::Done });
                };
                (middle(rows), Box::new(set))
            });
            write("timeline", (440., 340.), &|| {
                let now = Value::new(0);
                let list = order(t, &now).w(300.);
                (middle(list), Box::new(move |ui, to| now.set(ui, to as usize)))
            });
            write("dark-switch", (560., 350.), &|| (shop(tone == "dark"), still()));
        }
    }
}
