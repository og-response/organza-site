//! The look of Rolyn and the parts that came with it, for an Organza that has them:
//! `cargo run --release --manifest-path pictures/Cargo.toml --features rolyn --bin rolyn -- DIR`. It writes a film of each
//! to `DIR/films` and its first frame to `DIR/img`, light and dark. What the hand does is in `acts.rs`.

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("usage: rolyn DIR"));
    for part in ["films", "img"] {
        std::fs::create_dir_all(dir.join(part)).expect("make the folder");
    }
    films::write_all(&dir);
}

mod films {
    use std::path::Path;

    use organza::{Color, El, FONT_SEMIBOLD, Icon, IconId, MenuItem, Ui, View, div, icons, rgb, text};
    use organza_site_pictures::{act, open, play, save, tones, wanted};
    use organza_widgets::{Column, PaceOptions, Rolyn, SidebarItem, StripOptions, TabAct, Theme, Tool, Value};

    // sample: rolyn
    fn expense(color: Rolyn, dark: bool) -> El {
        let form = View::new((color, 0), move |(color, kind), view| {
            let theme = if dark { color.dark() } else { color.light() };
            let colors = Rolyn::ALL.map(|other| {
                let ring = if other == *color { theme.text } else { Color::TRANSPARENT };
                let dot = div().size(22.).rounded_full().bg(other.light().accent);
                let dot = div().p(3.).rounded_full().border(2.).border_color(ring).child(dot);
                dot.access_label(other.name()).on_click(view.on(move |s: &mut (Rolyn, usize)| s.0 = other))
            });
            let kinds =
                theme.segmented(&["Expense", "Income"], *kind, view.on_value(|s: &mut (Rolyn, usize), i| s.1 = i));
            let fields = div()
                .flex_row()
                .gap(10.)
                .child(theme.text_field("").placeholder("Note").flex_1())
                .child(theme.select(&["Main card", "Cash"], 0, |_, _| {}).w(140.));
            let last = div()
                .flex_row()
                .items_center()
                .gap(10.)
                .child(theme.primary_button("Save"))
                .child(theme.button("Cancel"))
                .child(div().flex_1())
                .child(text("Repeat").text_color(theme.muted))
                .child(theme.switch(true, |_, _| {}).access_label("Repeat"));
            let card = theme.card().text_color(theme.text).gap(16.).child(kinds).child(fields);
            card.child(theme.slider(0.6, |_, _| {}).w_full())
                .child(last)
                .child(div().flex_row().justify_between().children(colors))
        });
        form.el()
    }
    // end

    // sample: rolyn-window
    fn spending(theme: &Theme, kinds: [(&'static str, IconId, Color); 4], scan: IconId, say: IconId) -> El {
        let theme = theme.clone();
        let page = View::new((1, 0), move |&(kind, month): &(usize, usize), view| {
            // What lies on the page itself is as white as a card.
            let on_page = theme.clone().on_page();
            let places = kinds.map(|(name, sign, _)| SidebarItem::new(name).icon(sign));
            let places = on_page.sidebar(places, kind, view.on_value(|s: &mut (usize, usize), i| s.0 = i));
            let months = on_page.tab_strip(
                ["December", "November"],
                month,
                &StripOptions::default(),
                view.on_value(|s: &mut (usize, usize), act| {
                    if let TabAct::Open(i) = act {
                        s.1 = i;
                    }
                }),
            );
            let tools = [("Scan", scan), ("Speak", say)];
            let tools = tools.map(|(name, sign)| Tool::new(MenuItem::new(name, |_| {})).icon(sign));
            let bar = div().flex_row().items_center().gap(10.).child(on_page.tool_row(tools, "More"));
            let bar = bar.child(theme.primary_button("New expense"));
            let columns = [Column::new("Name", 150.), Column::new("Account", 110.), Column::new("Price", 80.).right()];
            let paid = PAID[kind][month];
            let table = theme.table(columns, paid.len(), move |row, column| paid[row][column].into());
            let main = div().flex_1().min_w_0().flex_col().gap(12.).child(months).child(bar);
            let all = div().relative().size_full().flex_row().gap(8.).p(18.).child(places.w(160.));
            let page = div().relative().size_full().bg(theme.background).child(theme.ambient_light(theme.accent));
            page.child(all.child(main.child(table.el().flex_1())))
        });
        div().size_full().child(page.el())
    }
    // end

    // sample: pace-bar
    fn food(theme: &Theme, cup: IconId) -> El {
        let (spent, share) = (Value::new(299.), Value::new(299_f32 / 520.));
        // Half of the month is over, and one dinner is planned.
        let pace = PaceOptions { pace: Some(0.5), planned: 0.1, color: None };
        let bar = theme.pace_bar(&share, pace).w_full().access_label("Food this month");
        let sum = theme.rolling_number(&spent, |v| format!("€{v:.0} of €520")).text_color(theme.muted);
        let pay = theme.button("Pay €150").on_click(move |ui, _| {
            let sum = if spent.get() > 520. { 299. } else { spent.get() + 150. };
            spent.set(ui, sum);
            share.set(ui, sum as f32 / 520.);
        });
        let name = text("Food").font_weight(FONT_SEMIBOLD).text_color(theme.text);
        let head = div().flex_row().items_center().justify_between().child(name).child(sum);
        let words = div().flex_1().min_w_0().flex_col().gap(4.).child(head).child(bar);
        let row = div().flex_row().items_center().gap(14.);
        let row = row.child(theme.gloss_tile(cup, rgb(0xf2a31b), 44.)).child(words);
        theme.card().child(row).child(div().flex_row().justify_end().child(pay))
    }
    // end

    // sample: pace-ring
    fn month(theme: &Theme) -> El {
        let (left, share) = (Value::new(420.), Value::new(0.54_f32));
        let pace = PaceOptions { pace: Some(0.6), planned: 0.12, color: None };
        let number = theme.rolling_number(&left, |v| format!("€{v:.0}")).text_size(32.).font_weight(700);
        let ring = theme.pace_ring(&share, pace).size(180.).access_label("All budgets");
        let ring = ring.child(text("Left").text_color(theme.muted)).child(number.text_color(theme.text));
        let pay = theme.primary_button("Pay the rent").on_click(move |ui, _| {
            let is_paid = share.get() > 0.6;
            share.set(ui, if is_paid { 0.54 } else { 0.86 });
            left.set(ui, if is_paid { 420. } else { 128. });
        });
        theme.card().items_center().gap(20.).child(ring).child(pay)
    }
    // end

    // sample: forecast-line
    fn until_payday(theme: &Theme, plain: Vec<f32>, trip: Vec<f32>) -> El {
        let line = Value::new(plain.clone());
        // Twelve days are known, and the rest is a guess.
        let shown = theme.forecast_line(&line, 12).access_label("Money left, until payday");
        let choice = theme.clone().on_page().segmented(&["As usual", "With a trip"], 0, move |ui, k| {
            line.set(ui, [&plain, &trip][k].clone());
        });
        let days = div().flex_row().justify_between().text_color(theme.muted).text_size(13.);
        let days = days.child(text("19 Dec")).child(text("Payday"));
        div()
            .w_full()
            .flex_col()
            .gap(12.)
            .child(shown)
            .child(days)
            .child(div().flex_row().justify_center().child(choice))
    }
    // end

    // sample: gloss-tile
    fn categories(theme: &Theme, kinds: [(&'static str, IconId, Color); 4]) -> El {
        let theme = theme.clone();
        let row = View::new(1, move |chosen, view| {
            let tiles = kinds.iter().enumerate().map(|(i, &(name, sign, color))| {
                let tile =
                    if i == *chosen { theme.gloss_tile(sign, color, 56.) } else { theme.quiet_tile(sign, color, 44.) };
                let place = div().size(56.).flex().items_center().justify_center().child(tile);
                let words = text(name).text_color(if i == *chosen { theme.text } else { theme.muted });
                let all = div().w(84.).flex_col().items_center().gap(6.).child(place).child(words);
                all.access_label(name).on_click(view.on(move |chosen: &mut usize| *chosen = i))
            });
            theme.card().flex_row().justify_between().children(tiles)
        });
        row.el()
    }
    // end

    // sample: ambient-light
    fn category(theme: &Theme, kinds: [(&'static str, IconId, Color); 4], spent: [&'static str; 4]) -> El {
        let theme = theme.clone();
        let page = View::new(0, move |chosen: &usize, view| {
            let (_, sign, color) = kinds[*chosen];
            let names = kinds.map(|(name, ..)| name);
            let choice = theme.clone().on_page();
            let choice = choice.segmented(&names, *chosen, view.on_value(|chosen: &mut usize, i| *chosen = i));
            let number = text(spent[*chosen]).text_size(40.).font_weight(700).text_color(theme.text);
            let words = div().relative().flex_col().items_center().gap(14.).p(24.).child(div().pb(10.).child(choice));
            let words = words.child(theme.gloss_tile(sign, color, 52.)).child(number);
            let words = words.child(text("spent this month").text_color(theme.muted));
            let page = div().relative().size_full().bg(theme.background).child(theme.ambient_light(color));
            page.child(words)
        });
        page.el()
    }
    // end

    // sample: floating-bar
    fn with_bar(theme: &Theme, page: El, [scan, say, add]: [IconId; 3]) -> El {
        let (fill, ink) = theme.main_button.unwrap_or((theme.accent, theme.on_accent));
        let button = |sign, name| theme.icon_button(sign, name).size(44.).rounded_full();
        let say = button(say, "Say it").size(52.).bg(fill).hover_bg(fill.opacity(0.85)).text_color(ink);
        let bar = theme.floating_bar().child(button(scan, "Scan")).child(say).child(button(add, "Add"));
        let foot = div().absolute().left(0.).right(0.).bottom(16.).flex_row().justify_center().child(bar);
        div().relative().size_full().flex_col().child(theme.scroll_area(page).flex_1().min_h_0()).child(foot)
    }
    // end

    /// A bag, a fork with a knife, a pad for games, a tram, corners round a text and a microphone.
    const SIGNS: [&str; 6] = [
        r#"<path d="M5 8h14l1 11.500a1.5 1.5 0 0 1-1.500 1.500h-13A1.500 1.500 0 0 1 4 19.500z"/><path LINE d="M8.500 9V7a3.500 3.500 0 0 1 7 0v2"/>"#,
        r#"<path LINE d="M6 3v5a2.500 2.500 0 0 0 5 0V3M8.500 3v18"/><path d="M15 21V3c3 1.200 4 4.500 4 8 0 1.800-.8 2.500-2 2.500V21z"/>"#,
        r#"<path fill-rule="evenodd" d="M7.500 6.500h9c3 0 4.700 3 5.300 7.500.4 3-2.800 4.600-4.700 2.200L15.700 14.500H8.300L6.900 16.200C5 18.600 1.800 17 2.200 14 2.800 9.500 4.500 6.500 7.500 6.500zM7.300 8.700v1.300H6v1.500h1.300v1.300h1.500v-1.300h1.300V10H8.800V8.700zM15 9.200v1.700h1.700V9.200zM17 11.100v1.700h1.700v-1.700z"/>"#,
        r#"<path fill-rule="evenodd" d="M8 4h8a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3H8a3 3 0 0 1-3-3V7a3 3 0 0 1 3-3zM7.500 7v4.500h9V7zM8 13.500v2h2v-2zM14 13.500v2h2v-2z"/><path LINE d="M8.500 18.500L7 21.500M15.500 18.500l1.500 3"/>"#,
        r#"<path LINE d="M4 8V5.500A1.500 1.500 0 0 1 5.500 4H8M16 4h2.500A1.500 1.500 0 0 1 20 5.500V8M20 16v2.500a1.500 1.500 0 0 1-1.500 1.500H16M8 20H5.500A1.500 1.500 0 0 1 4 18.500V16M8 9.500h8M8 12.500h8M8 15.500h4.500"/>"#,
        r#"<rect x="9" y="3" width="6" height="11" rx="3"/><path LINE d="M5.500 11.500a6.500 6.500 0 0 0 13 0M12 18v3"/>"#,
    ];
    const LINE: &str = r#"fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round""#;

    /// What was paid for each kind of thing, in December and in November.
    const PAID: [[&[[&str; 3]]; 2]; 4] = [
        [
            &[
                ["Winter coat", "Savings", "€89.00"],
                ["Gloves", "Main card", "€14.50"],
                ["Books", "Main card", "€31.20"],
            ],
            &[["Boots", "Savings", "€74.00"]],
        ],
        [
            &[
                ["Lunch", "Main card", "€12.40"],
                ["Green Market", "Cash", "€23.15"],
                ["Corner Bakery", "Cash", "€4.60"],
                ["Groceries", "Main card", "€46.25"],
            ],
            &[["Dinner", "Main card", "€38.90"], ["Groceries", "Main card", "€52.10"]],
        ],
        [
            &[["Board game", "Main card", "€31.70"], ["Cinema", "Main card", "€11.50"]],
            &[["Concert", "Savings", "€45.00"]],
        ],
        [
            &[
                ["Tram ticket", "Main card", "€2.80"],
                ["Night bus", "Main card", "€3.10"],
                ["Train", "Savings", "€38.00"],
            ],
            &[["Taxi", "Main card", "€16.40"], ["Tram ticket", "Main card", "€2.80"]],
        ],
    ];

    /// The days of the month that are known, and how it goes on as usual.
    const DAYS: [f32; 27] = [
        2350., 2210., 1900., 1874., 1880., 1890., 1882., 1900., 1905., 1860., 1852., 1856., 1862., 1858., 1870., 1874.,
        1880., 1890., 1888., 1900., 1906., 1912., 1908., 1915., 1926., 1932., 1940.,
    ];

    fn add(ui: &mut Ui, shape: &str) -> IconId {
        let svg = format!(r#"<svg viewBox="0 0 24 24">{}</svg>"#, shape.replace("LINE", LINE));
        ui.add_icon(Icon::from_svg(&svg).expect("a valid icon"))
    }

    fn kinds(ui: &mut Ui) -> [(&'static str, IconId, Color); 4] {
        let kinds =
            [("Shopping", 0xe0468f), ("Food", 0xf2a31b), ("Games", 0x9a5be0), ("Transport", 0x1f6ff2)].into_iter();
        let all: Vec<_> = kinds.zip(SIGNS).map(|((name, color), sign)| (name, add(ui, sign), rgb(color))).collect();
        all.try_into().expect("four of them")
    }

    /// A list that is longer than its window.
    fn payments(ui: &mut Ui, theme: &Theme) -> El {
        let kinds = kinds(ui);
        let rows = ["€48.20", "€12.90", "€59.00", "€3.40", "€21.75", "€8.60", "€34.10", "€2.80", "€17.30", "€6.45"];
        let rows = rows.iter().enumerate().map(|(i, sum)| {
            let (name, sign, color) = kinds[(i * 3 + i / 4) % 4];
            let row = div().flex_row().items_center().gap(12.).child(theme.gloss_tile(sign, color, 36.));
            row.child(text(name).flex_1()).child(text(*sum).font_weight(FONT_SEMIBOLD))
        });
        let card = theme.card().gap(14.).text_color(theme.text).children(rows);
        div().p(20.).pb(90.).flex_col().child(card)
    }

    pub fn write_all(dir: &Path) {
        for (tone, site) in tones() {
            let dark = tone == "dark";
            let t = &if dark { Rolyn::default().dark() } else { Rolyn::default().light() };
            let write = |name: &str, size: (f64, f64), make: &dyn Fn(&mut Ui) -> El| {
                let name_tone = format!("{name}-{tone}");
                if !wanted(&name_tone) {
                    return;
                }
                let mut app = open(size, site.background, |ui| {
                    let el = make(ui);
                    let page = div().size_full().flex_col().items_center().justify_center().text_size(t.text_size);
                    // The look has a ground of its own, so it lies on that of the site as a window does. What the page
                    // holds is cut to a box without round corners: a frame in the colour of the site rounds them.
                    let edge = div().absolute().top(-12.).left(-12.).right(-12.).bottom(-12.).ignore_pointer();
                    let edge = edge.border(12.).border_color(site.background).rounded(24.);
                    ui.append(ui.root(), page.relative().bg(t.background).child(el).child(edge));
                    Box::new(())
                });
                save(&mut app, &dir.join("img"), &name_tone, size, None);
                play(app, dir, &name_tone, size, act(name).expect("it moves"), |_, _| {});
            };
            write("rolyn", (560., 380.), &|_| div().w(460.).child(expense(Rolyn::default(), dark)));
            write("rolyn-window", (700., 400.), &|ui| {
                let (kinds, scan, say) = (kinds(ui), add(ui, SIGNS[4]), add(ui, SIGNS[5]));
                spending(t, kinds, scan, say)
            });
            write("pace-bar", (520., 220.), &|ui| {
                let cup = add(ui, SIGNS[1]);
                div().w(440.).child(food(t, cup))
            });
            write("pace-ring", (420., 340.), &|_| div().w(300.).child(month(t)));
            write("forecast-line", (600., 260.), &|_| {
                let trip = DAYS.iter().enumerate().map(|(i, v)| if i > 16 { v - 420. } else { *v }).collect();
                div().w(540.).child(until_payday(t, DAYS.to_vec(), trip))
            });
            write("gloss-tile", (500., 190.), &|ui| {
                let kinds = kinds(ui);
                div().w(420.).child(categories(t, kinds))
            });
            write("ambient-light", (560., 320.), &|ui| {
                let kinds = kinds(ui);
                div().size_full().child(category(t, kinds, ["€112.00", "€299.00", "€39.00", "€74.00"]))
            });
            write("floating-bar", (460., 380.), &|ui| {
                let signs =
                    [add(ui, SIGNS[4]), add(ui, SIGNS[5]), ui.add_icon(Icon::from_svg(icons::PLUS).expect("valid"))];
                let page = payments(ui, t);
                with_bar(t, page, signs).size_full()
            });
        }
    }
}
