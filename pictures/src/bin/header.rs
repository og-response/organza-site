//! The parts of the header of a window, for an Organza that has them:
//! `cargo run --release --manifest-path pictures/Cargo.toml --features header --bin header -- DIR`. It writes a film of each
//! to `DIR/films` and one frame of it to `DIR/img`, light and dark. What the hand does is in `acts.rs`.

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("usage: header DIR"));
    for part in ["films", "img"] {
        std::fs::create_dir_all(dir.join(part)).expect("make the folder");
    }
    films::write_all(&dir);
}

mod films {
    use std::path::Path;

    use organza::{El, Icon, Menu, MenuItem, Slot, Ui, View, div, icon, icons, point, text};
    use organza_site_pictures::{act, open, play, tones, wanted};
    use organza_widgets::{SearchOptions, StripOptions, StripTab, TabAct, Theme, Tool, Value, WindowBarOptions};

    // sample: window-bar
    fn header(theme: &Theme, tabs: El, tools: El, options: &WindowBarOptions) -> El {
        // The window has `decorations: false`, and `window_buttons: Some((14., 13.))` for macOS.
        let bar = theme.window_bar(div().px(6.).min_w_0().flex_row().child(tabs), options);
        div().w_full().flex_col().child(bar).child(tools)
    }
    // end

    // sample: tab-strip
    fn folders(theme: &Theme) -> El {
        struct Open {
            names: Vec<&'static str>,
            chosen: usize,
        }
        let theme = theme.clone();
        let open = Open { names: vec!["Projects", "Pictures", "Letters"], chosen: 0 };
        let strip = View::new(open, move |open, view| {
            let tabs = open.names.iter().map(|&name| StripTab::new(name).changed(name == "Letters"));
            let act = view.on_value(|open: &mut Open, act| match act {
                TabAct::Add => open.names.push("Downloads"),
                act => act.apply(&mut open.names, &mut open.chosen),
            });
            theme.tab_strip(tabs, open.chosen, &StripOptions::default(), act)
        });
        strip.el()
    }
    // end

    // sample: search-field
    fn find(theme: &Theme, words: &Value<String>, on_change: impl FnMut(&mut Ui, String) + 'static) -> El {
        let options = SearchOptions {
            placeholder: "Search Projects".into(),
            // The app gives the focus to what `field` holds when the key is pressed.
            key: "cmd-f".parse().ok(),
            ..Default::default()
        };
        theme.search_field(words, &options, on_change)
    }
    // end

    // sample: tool-row
    fn tools(ui: &mut Ui, theme: &Theme) -> El {
        let star = ui.add_icon(Icon::from_svg(icons::STAR).expect("a valid icon"));
        let say = |name: &'static str| MenuItem::new(name, move |_| println!("{name}"));
        let sort = Menu::new("Sort by").item(say("Name")).item(say("Size"));
        let tools = [
            Tool::new(say("Mark")).icon(star),
            Tool::new(MenuItem::submenu(sort)),
            Tool::new(say("Share")),
            Tool::new(say("Compress")),
            Tool::new(say("Move to folder")),
        ];
        theme.toolbar().child(theme.tool_row(tools, "More")).child(theme.primary_button("New"))
    }
    // end

    const FILES: [(&str, &str); 4] =
        [("Harbour", "4 items"), ("Lighthouse", "12 items"), ("Moss", "9 items"), ("Night market", "31 items")];

    /// The folders with `words` in their names.
    fn list(ui: &mut Ui, theme: &Theme, words: &str) -> El {
        let folder = ui.add_icon(Icon::from_svg(icons::FOLDER).expect("a valid icon"));
        let words = words.to_lowercase();
        let rows = FILES.iter().filter(|(name, _)| name.to_lowercase().contains(&words)).map(|&(name, size)| {
            let picture = icon(folder).size(16.).text_color(theme.muted);
            let row = div().flex_row().items_center().gap(10.).px(10.).h(theme.control).rounded(theme.radius);
            let row = row.hover_bg(theme.hover).child(picture).child(text(name).flex_1());
            row.child(text(size).text_color(theme.muted))
        });
        let rows: Vec<El> = rows.collect();
        div().flex_col().p(10.).text_size(theme.text_size).children(rows)
    }

    /// A window with `head` over a list of folders.
    fn window(theme: &Theme, head: El, rows: El) -> El {
        let window = div().flex_col().rounded(10.).border(1.).border_color(theme.border).bg(theme.surface);
        let window = window.shadow(theme.text.opacity(0.12), point(0., 8.), 28., -8.);
        window.overflow_hidden().text_size(theme.text_size).text_color(theme.text).child(head).child(rows)
    }

    pub fn write_all(dir: &Path) {
        for (tone, theme) in tones() {
            let t = &theme.compact();
            type Set = Box<dyn FnMut(&mut Ui, f32)>;
            let write = |name: &str, size: (f64, f64), make: &dyn Fn(&mut Ui) -> (El, Set)| {
                let name_tone = format!("{name}-{tone}");
                if !wanted(&name_tone) {
                    return;
                }
                let mut set: Option<Set> = None;
                let app = open(size, t.background, |ui| {
                    let (el, change) = make(ui);
                    set = Some(change);
                    let page = div().size_full().flex_col().items_center().justify_center().text_color(t.text);
                    ui.append(ui.root(), page.child(el));
                    Box::new(())
                });
                let mut set = set.expect("the page is made");
                play(app, dir, &name_tone, size, act(name).expect("it moves"), |ui, to| set(ui, to));
            };
            let still = || -> Set { Box::new(|_, _| {}) };
            write("window-bar", (640., 300.), &|ui| {
                let row = tools(ui, t);
                // The picture shows the buttons that the bar has on Windows and Linux.
                let options = WindowBarOptions { buttons: true, ..Default::default() };
                let head = header(t, folders(t), row, &options);
                let rows = list(ui, t, "");
                (window(t, head, rows).w(580.), still())
            });
            write("tab-strip", (520., 120.), &|_| (div().w(440.).flex_row().child(folders(t)), still()));
            write("search-field", (460., 240.), &|ui| {
                let rows = Slot::default();
                let (shown, theme) = (rows.clone(), t.clone());
                let field = find(t, &Value::new(String::new()), move |ui, words| {
                    let new = list(ui, &theme, &words);
                    if let Some(rows) = shown.get() {
                        ui.clear_children(rows);
                        ui.append(rows, new);
                    }
                });
                let first = list(ui, t, "");
                let page = div().w(360.).h(190.).flex_col().gap(8.).child(field.w_full());
                (page.child(div().slot(&rows).flex_col().child(first)), still())
            });
            write("tool-row", (600., 220.), &|ui| {
                let row = tools(ui, t);
                let frame = Slot::default();
                let el = div().slot(&frame).w(540.).border(1.).border_color(t.border);
                let mut is_narrow = false;
                let set = move |ui: &mut Ui, to: f32| {
                    // First it gets narrow, and then as wide as it was.
                    let share = if is_narrow { 1. - to } else { to };
                    is_narrow ^= to == 1.;
                    if let Some(frame) = frame.get() {
                        let width = 540. - 260. * share * share * (3. - 2. * share);
                        ui.set_style(frame, |s| s.size.width = organza::style::Dimension::Length(width));
                    }
                };
                (div().size_full().p(30.).flex_col().child(el.child(row)), Box::new(set))
            });
        }
    }
}
