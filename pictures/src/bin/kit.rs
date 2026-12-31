//! The pictures of the widgets for forms, for the ways through an app and for data, drawn without a window:
//! `cargo run --release --manifest-path pictures/Cargo.toml --bin kit -- DIR`, or `DIR films` for a film of each. As in `site.rs`, each picture is written
//! light and dark, and the code between `// sample: NAME` and `// end` is what the site shows beside it.

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("usage: kit DIR"));
    let films = std::env::args().nth(2).is_some_and(|what| what == "films");
    std::fs::create_dir_all(&dir).expect("make the folder");
    pictures::write_all(&dir, films);
}

mod pictures {
    use std::path::Path;

    use organza::{
        Color, El, Event, FONT_SEMIBOLD, Icon, Key, Menu, MenuItem, NodeId, Point, Slot, Ui, div, icons, point, rgb,
        text,
    };
    use organza_site_pictures::{act, open, play, save, stage, tones};
    use organza_widgets::{
        Chat, ChatMessage, Confirm, DiffOptions, DockLayout, DockOptions, DockPanel, Series, Setting, SettingsOptions,
        SettingsPage, ShortcutOptions, SidebarItem, Theme, Time, TimeOptions, Tone, Value,
    };

    // sample: field
    fn sign_up(theme: &Theme) -> El {
        let name = theme.text_field("Ada Lovelace").w_full();
        let advice = |mail: &str| mail.ends_with('@').then(|| "Write the part after the @".to_string());
        let wrong = Value::new(advice("ada@"));
        let told = wrong.clone();
        let mail = theme.text_field("ada@").w_full().on_change(move |ui, field| {
            let error = advice(ui.input_text(field).unwrap_or_default());
            told.set(ui, error);
        });
        div()
            .w(300.)
            .flex_col()
            .gap(16.)
            .child(theme.field("Name", name).hint("As in your passport"))
            .child(theme.field("Email", mail).error(&wrong))
    }
    // end

    // sample: code-field
    fn code(theme: &Theme) -> El {
        let field = theme.code_field("000-000", "4711", |_, code| {
            if code.len() == 6 {
                println!("ask the server about {code}");
            }
        });
        field.access_label("The code from the message")
    }
    // end

    // sample: time-field
    fn opening(theme: &Theme) -> El {
        let day = TimeOptions { first: Time::new(8, 0, 0), last: Time::new(18, 0, 0), ..Default::default() };
        let evening = TimeOptions { twelve_hours: true, ..Default::default() };
        div()
            .flex_row()
            .gap(12.)
            .child(theme.time_field(Time::new(9, 30, 0), &day, |_, time| println!("opens at {time:?}")))
            .child(theme.time_field(Time::new(21, 45, 0), &evening, |_, time| println!("closes at {time:?}")))
    }
    // end

    // sample: multi-select
    fn threads(theme: &Theme) -> El {
        let kinds = ["Cotton", "Flax", "Hemp", "Linen", "Silk", "Viscose", "Wool"];
        let field = theme.multi_select(&kinds, vec![4, 3], |_, chosen| println!("chosen: {chosen:?}"));
        field.w(300.).access_label("Threads")
    }
    // end

    // sample: shortcut-field
    fn quick_note(theme: &Theme) -> El {
        let keys: Key = "cmd-shift-n".parse().expect("a key");
        let field = theme.shortcut_field(Some(keys), &ShortcutOptions::default(), |_, keys| println!("now {keys:?}"));
        div().w(260.).child(theme.field("Quick note", field.w_full()).hint("Opens an empty note"))
    }
    // end

    // sample: rating
    fn stars(theme: &Theme) -> El {
        theme.rating(4, 5, |_, stars| println!("{stars} stars")).access_label("How was the cloth?")
    }
    // end

    // sample: toggle-button
    fn format(ui: &mut Ui, theme: &Theme) -> El {
        let star = ui.add_icon(Icon::from_svg(icons::STAR).expect("a valid icon"));
        div()
            .flex_row()
            .items_center()
            .gap(12.)
            .child(theme.toggle_group(&["Bold", "Italic", "Underline"], vec![0, 2], |_, on| println!("on: {on:?}")))
            .child(theme.toggle_button("Wrap", true, |_, on| println!("wrap: {on}")))
            .child(theme.icon_toggle(star, "Mark", false, |_, on| println!("marked: {on}")))
    }
    // end

    // sample: menu-button
    fn save_ways(theme: &Theme) -> El {
        let ways = || {
            Menu::new("Ways to save")
                .item(
                    MenuItem::new("Save as…", |_| println!("save as")).shortcut("cmd-shift-s".parse().expect("a key")),
                )
                .item(MenuItem::new("Save a copy", |_| println!("save a copy")))
        };
        div()
            .flex_row()
            .gap(12.)
            .child(theme.split_button("Save", ways(), |_, _| println!("save")))
            .child(theme.menu_button("Export", ways()))
    }
    // end

    // sample: sidebar
    fn places(ui: &mut Ui, theme: &Theme) -> El {
        let mut place = |svg: &str, name: &str| {
            SidebarItem::new(name).icon(ui.add_icon(Icon::from_svg(svg).expect("a valid icon")))
        };
        let items = [
            place(icons::MAIL, "Inbox").badge("12"),
            place(icons::STAR, "Marked"),
            place(icons::CLOCK, "Later").badge("3"),
            place(icons::FOLDER, "Harbour").section("Projects"),
            place(icons::FOLDER, "Weaving mill"),
        ];
        theme.sidebar(items, 0, |_, index| println!("place {index}")).access_label("Places")
    }
    // end

    fn rail(ui: &mut Ui, theme: &Theme) -> El {
        let mut place = |svg: &str, name: &str| {
            SidebarItem::new(name).icon(ui.add_icon(Icon::from_svg(svg).expect("a valid icon")))
        };
        let items = [
            place(icons::MAIL, "Inbox").badge("12"),
            place(icons::STAR, "Marked"),
            place(icons::CLOCK, "Later").badge("3"),
            place(icons::FOLDER, "Harbour").section("Projects"),
            place(icons::FOLDER, "Weaving mill"),
        ];
        theme.sidebar_rail(items, 0, |_, _| {}).access_label("Places")
    }

    // sample: toolbar
    fn document(ui: &mut Ui, theme: &Theme) -> El {
        let mut tool = |svg: &str, name: &str| {
            let id = ui.add_icon(Icon::from_svg(svg).expect("a valid icon"));
            theme.tooltip(theme.icon_button(id, name), name)
        };
        let tools = theme
            .toolbar()
            .access_label("Document")
            .child(tool(icons::PLUS, "New page"))
            .child(tool(icons::DOWNLOAD, "Save as a file"))
            .child(theme.divider())
            .child(theme.toggle_group(&["Bold", "Italic"], vec![1], |_, on| println!("on: {on:?}")))
            .child(div().flex_1())
            .child(tool(icons::SEARCH, "Find"));
        let state = theme
            .status_bar()
            .child(text("Saved a minute ago"))
            .child(div().flex_1())
            .child(text("Line 12, column 4"))
            .child(text("284 words"));
        div().size_full().flex_col().child(tools).child(div().flex_1()).child(state)
    }
    // end

    // sample: breadcrumb
    fn way(theme: &Theme) -> El {
        let path = ["Home", "Work", "Mill", "Cloth", "Organza", "Shot blue"];
        theme.breadcrumb(&path, |_, place| println!("open place {place}"))
    }
    // end

    // sample: pagination
    fn pages(theme: &Theme) -> El {
        theme.pagination(5, 24, |_, page| println!("page {}", page + 1)).access_label("Pages")
    }
    // end

    // sample: stepper
    fn order(theme: &Theme) -> El {
        theme.stepper(&["Address", "Payment", "Check"], 1, |_, step| println!("back to {step}")).w(420.)
    }
    // end

    // sample: carousel
    fn tour(theme: &Theme) -> El {
        let page = |title: &str, words: &str, from: Color, to: Color| {
            let title = text(title).text_size(24.).font_weight(FONT_SEMIBOLD);
            let words = text(words).text_size(14.).line_height(21.);
            let page = div().h(170.).p(24.).flex_col().justify_end().gap(6.).rounded(12.);
            page.bg_gradient(135., from, to).text_color(rgb(0xffffff)).child(title).child(words)
        };
        let (blue, night, gold) = (rgb(0x2743d6), rgb(0x16235f), rgb(0x9a5b00));
        let pages = [
            ("Welcome", page("Threads of two colours", "Blue one way and gold the other.", blue, night)),
            ("Your drafts", page("Your drafts", "Each one is a file that you own.", night, blue)),
            ("Ready", page("Ready", "Press a square to begin.", gold, night)),
        ];
        theme.carousel(pages, 0, |_, page| println!("page {page}")).access_label("Tour").w(380.)
    }
    // end

    // sample: settings
    fn preferences(ui: &mut Ui, theme: &Theme) -> El {
        let mut sign = |svg: &str| ui.add_icon(Icon::from_svg(svg).expect("a valid icon"));
        let login = Setting::new("Open at login", theme.switch(true, |_, on| println!("login: {on}")));
        let sounds = Setting::new("Sounds", theme.switch(false, |_, on| println!("sounds: {on}")));
        let size = Setting::new("Text size", theme.select(&["Small", "Medium", "Large"], 1, |_, _| {}))
            .hint("In all windows")
            .keywords("font zoom");
        let notes = Setting::new("Your notes", theme.button("Export")).hint("All of them in one file");
        let general = SettingsPage::new("General").icon(sign(icons::BOLT));
        let pages = [
            general.group("Start", [login, sounds]).group("Reading", [size]).group("Data", [notes]),
            SettingsPage::new("Account").icon(sign(icons::USER)),
            SettingsPage::new("Privacy").icon(sign(icons::LOCK)),
        ];
        theme.settings(pages, 0, &SettingsOptions::default(), |_, page| println!("page {page}")).size_full()
    }
    // end

    // sample: dock
    fn workshop(theme: &Theme, saved: &str) -> El {
        let words = |words: &str| {
            let words = text(words).text_size(13.).line_height(21.).text_color(theme.muted);
            div().flex_1().p(14.).child(words)
        };
        let code =
            theme.code_editor("rust", "fn main() {\n    let cloth = weave(warp(), weft());\n    show(cloth);\n}\n");
        let panels = [
            DockPanel::new("files", "Files", words("src\n    main.rs\n    loom.rs\nCargo.toml")),
            DockPanel::new("code", "main.rs", code.el().flex_1()),
            DockPanel::new("loom", "loom.rs", words("")).closable(),
            DockPanel::new("output", "Output", words("Finished in 0.41 s")).closable(),
        ];
        let first = DockLayout::row([
            (0.27, DockLayout::tabs(["files"])),
            (
                0.73,
                DockLayout::column([(0.66, DockLayout::tabs(["code", "loom"])), (0.34, DockLayout::tabs(["output"]))]),
            ),
        ]);
        let layout = saved.parse().unwrap_or(first);
        theme.dock(panels, layout, &DockOptions::default(), |_, layout| println!("save {layout}")).size_full()
    }
    // end

    // sample: confirm
    fn empty_the_bin(theme: &Theme) -> El {
        let ask = theme.clone();
        theme.danger_button("Empty the bin").on_click(move |ui, _| {
            let question = Confirm::new("Delete 24 files?", "Delete", |_| println!("deleted"));
            ask.open_confirm(ui, question.words("They cannot be brought back.").danger());
        })
    }
    // end

    // sample: hover-card
    fn author(theme: &Theme) -> El {
        let t = theme.clone();
        let name = text("Ada Lovelace").text_size(15.).font_weight(FONT_SEMIBOLD).text_color(theme.accent);
        theme.hover_card(div().focusable().rounded(4.).child(name), move || {
            let words = div()
                .flex_col()
                .gap(2.)
                .child(text("Ada Lovelace").font_weight(FONT_SEMIBOLD))
                .child(text("Wrote the first program").text_color(t.muted));
            let who = div().flex_row().items_center().gap(12.).child(t.avatar("Ada Lovelace", None)).child(words);
            div().flex_col().gap(14.).child(who).child(t.button("Follow").on_click(|_, _| println!("follow")))
        })
    }
    // end

    // sample: description-list
    fn about_order(theme: &Theme) -> El {
        let words = |words: &str| text(words).text_size(theme.text_size).text_color(theme.text);
        let rows = [
            ("Number", words("2041")),
            ("State", theme.badge("Paid", Tone::Success)),
            ("Sent to", words("Ada Lovelace, 12 St James's Square, London")),
            ("Weight", words("1.4 kg")),
        ];
        theme.description_list(rows).w(320.)
    }
    // end

    // sample: chart
    fn sold(theme: &Theme) -> El {
        let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];
        let series = [
            Series::bars("Sold", [32., 41., 38., 56., 61., 52., 70., 84.]),
            Series::line("Planned", [30., 36., 44., 50., 58., 62., 68., 74.]),
        ];
        let chart = theme.chart(months, series).format(|metres| format!("{metres} m"));
        chart.el().w(460.).h(250.).access_label("Cloth sold by month")
    }
    // end

    // sample: pie-chart
    fn disk(theme: &Theme) -> El {
        let parts = [("Photos", 120.), ("Apps", 64.), ("Letters", 18.), ("Free", 72.)];
        theme.pie_chart(parts, |gb| format!("{gb} GB")).w(400.).access_label("The disk")
    }
    // end

    // sample: diff
    const BEFORE: &str = "fn price(metres: f32) -> f32 {\n    let price = metres * 24.;\n    price\n}\n";
    const AFTER: &str =
        "fn price(metres: f32, silk: bool) -> f32 {\n    let price = metres * by_kind(silk);\n    price.round()\n}\n";

    fn review(theme: &Theme) -> El {
        let diff = theme.diff("rust", BEFORE, AFTER).options(DiffOptions::default());
        let (removed, added) = diff.changed_lines();
        println!("{removed} lines out, {added} in");
        diff.el().size_full()
    }
    // end

    // sample: chat
    fn talk(theme: &Theme) -> (Chat, El) {
        let chat = theme.chat([
            ChatMessage::by("Grace Hopper", "Did the new loom start?").time("10:32"),
            ChatMessage::own("It did, and the first metre is done.").time("10:33"),
            ChatMessage::by("Grace Hopper", "How does it look in the sun?").time("10:33"),
            ChatMessage::own("Blue from here, gold from there.").time("10:34"),
        ]);
        let sent = chat.clone();
        let field = theme.text_field("").placeholder("Message").w_full().on_submit(move |ui, field| {
            let words = ui.input_text(field).unwrap_or_default().to_string();
            sent.push(ui, ChatMessage::own(words));
            ui.set_input_text(field, "");
        });
        // The app keeps `chat` in its state, to add the messages that come.
        let page = div().size_full().flex_col().child(chat.el().flex_1()).child(div().p(12.).child(field));
        (chat, page)
    }
    // end

    /// A piece of an app: `el` in a box with a border.
    fn framed(theme: &Theme, (w, h): (f32, f32), el: El) -> El {
        let frame = div().w(w).h(h).flex_col().bg(theme.surface).border(1.).border_color(theme.border);
        frame.overflow_hidden().child(el)
    }

    fn middle(ui: &Ui, node: NodeId) -> Point {
        ui.bounds(node).expect("laid out").center()
    }

    fn press(ui: &mut Ui, pos: Point) {
        ui.dispatch(Event::MouseDown { pos });
        ui.dispatch(Event::MouseUp { pos });
    }

    pub fn write_all(dir: &Path, films: bool) {
        for (tone, theme) in tones() {
            let t = &theme;
            let friend = std::cell::RefCell::new(None::<Chat>);
            // What `make` returns stands in the middle. `first` gets the node, and then so many frames go by.
            let write = |name: &str,
                         size: (f64, f64),
                         is_high: bool,
                         make: &dyn Fn(&mut Ui) -> El,
                         first: &dyn Fn(&mut Ui, NodeId),
                         frames: u32| {
                let slot = Slot::default();
                let mut app = open(size, t.background, |ui| {
                    let el = make(ui).slot(&slot);
                    if is_high {
                        // Near the top, so that what it opens fits under it.
                        ui.append(ui.root(), div().size_full().pt(28.).flex_col().items_center().child(el));
                    } else {
                        stage(ui, el);
                    }
                    Box::new(())
                });
                if films {
                    let Some(steps) = act(name) else { return };
                    // What the app itself does while the hand rests.
                    let answers = |ui: &mut Ui, _: f32| {
                        let answer = ChatMessage::by("Grace Hopper", "41 grams a square metre.").time("10:35");
                        friend.borrow().as_ref().expect("the chat is on the page").push(ui, answer);
                    };
                    return play(app, dir, &format!("{name}-{tone}"), size, steps, answers);
                }
                first(app.ui(), slot.get().expect("it is on the page"));
                (0..frames).for_each(|_| app.frame());
                save(&mut app, dir, &format!("{name}-{tone}"), size, None);
            };
            let still = |_: &mut Ui, _: NodeId| {};
            write("field", (400., 270.), false, &|_| sign_up(t), &still, 1);
            write("code-field", (400., 130.), false, &|_| code(t), &still, 1);
            write("time-field", (400., 130.), false, &|_| opening(t), &still, 1);
            write("multi-select", (400., 340.), true, &|_| threads(t), &|ui, el| press(ui, middle(ui, el)), 30);
            write("shortcut-field", (400., 170.), false, &|_| quick_note(t), &still, 1);
            write("rating", (400., 110.), false, &|_| stars(t), &still, 1);
            write("toggle-button", (440., 120.), false, &|ui| format(ui, t), &still, 1);
            let open_first = |ui: &mut Ui, el: NodeId| {
                let b = ui.bounds(el).expect("laid out");
                press(ui, point(b.x + 80., b.center().y));
            };
            write("menu-button", (400., 190.), true, &|_| save_ways(t), &open_first, 30);
            let both = |ui: &mut Ui| {
                let (wide, narrow) = (places(ui, t), rail(ui, t));
                let row = div().flex_row().gap(28.).child(framed(t, (220., 236.), wide.size_full()));
                row.child(framed(t, (58., 236.), narrow.size_full()))
            };
            write("sidebar", (400., 280.), false, &both, &still, 1);
            let bars = |ui: &mut Ui| {
                let page = document(ui, t);
                framed(t, (460., 180.), page)
            };
            write("toolbar", (520., 230.), false, &bars, &still, 1);
            write("breadcrumb", (440., 110.), false, &|_| way(t), &still, 1);
            write("pagination", (440., 110.), false, &|_| pages(t), &still, 1);
            write("stepper", (480., 130.), false, &|_| order(t), &still, 1);
            write("carousel", (440., 260.), false, &|_| tour(t), &still, 1);
            let settings = |ui: &mut Ui| {
                let page = preferences(ui, t);
                framed(t, (680., 400.), page)
            };
            write("settings", (740., 450.), false, &settings, &still, 1);
            write("dock", (700., 400.), false, &|_| framed(t, (640., 350.), workshop(t, "")), &still, 1);
            let ask = |ui: &mut Ui, el: NodeId| press(ui, middle(ui, el));
            write("confirm", (440., 240.), true, &|_| empty_the_bin(t), &ask, 40);
            let rest = |ui: &mut Ui, el: NodeId| {
                ui.dispatch(Event::MouseMove { pos: middle(ui, el) });
            };
            write("hover-card", (400., 210.), true, &|_| author(t), &rest, 80);
            write("description-list", (400., 210.), false, &|_| about_order(t), &still, 1);
            let august = |ui: &mut Ui, el: NodeId| {
                let b = ui.bounds(el).expect("laid out");
                ui.dispatch(Event::MouseMove { pos: point(b.x + b.w * 0.62, b.center().y) });
            };
            write("chart", (520., 300.), false, &|_| sold(t), &august, 30);
            write("pie-chart", (460., 220.), false, &|_| disk(t), &still, 1);
            write("diff", (560., 230.), false, &|_| framed(t, (510., 180.), review(t)), &still, 1);
            let talk = |_: &mut Ui| {
                let (chat, page) = talk(t);
                *friend.borrow_mut() = Some(chat);
                framed(t, (400., 330.), page)
            };
            write("chat", (460., 380.), false, &talk, &still, 2);
        }
    }
}
