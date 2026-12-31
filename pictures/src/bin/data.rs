//! The widgets for data that lives, for an Organza that has them:
//! `cargo run --release --manifest-path pictures/Cargo.toml --features data --bin data -- DIR`. It writes a film of each to
//! `DIR/films` and one frame of it to `DIR/img`, light and dark. What the hand does is in `acts.rs`.

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("usage: data DIR"));
    for part in ["films", "img"] {
        std::fs::create_dir_all(dir.join(part)).expect("make the folder");
    }
    films::write_all(&dir);
}

mod films {
    use std::path::Path;

    use organza::{El, Ui, View, div, rgb};
    use organza_site_pictures::{act, open, play, tones, wanted};
    use organza_widgets::{ActivityOptions, Date, Globe, GlobePlace, Theme};

    // sample: globe
    fn orders(theme: &Theme) -> Globe {
        let places = [
            GlobePlace::new("Baku", 40.4, 49.9).note("the mill").size(1.6),
            GlobePlace::new("Lyon", 45.8, 4.8).note("38 orders"),
            GlobePlace::new("Mumbai", 19.1, 72.9).note("52 orders"),
            GlobePlace::new("Nairobi", -1.3, 36.8).note("17 orders"),
            GlobePlace::new("Osaka", 34.7, 135.5).note("24 orders"),
        ];
        // Light flies on these again and again.
        theme.globe(places).ways([(0, 1), (0, 4)]).color(rgb(0xf5ae0a)).facing(22., 30.)
    }

    /// Call it when somebody orders cloth.
    fn ordered(ui: &mut Ui, globe: &Globe, place: usize) {
        globe.send(ui, place, 0);
    }
    // end

    // sample: activity-grid
    fn year(theme: &Theme, metres: impl IntoIterator<Item = u32>) -> El {
        let first = Date::new(2026, 1, 1).expect("a day");
        let options = ActivityOptions { today: Date::new(2026, 12, 31), ..Default::default() };
        // A view that draws it again with other counts has each day go to its new colour.
        let words = |day: Date, metres: u32| format!("{metres} m on {day}");
        theme.activity_grid(first, metres, &options, words).access_label("Cloth woven on each day of 2026")
    }
    // end

    // sample: flow-ribbons
    fn money(theme: &Theme) -> El {
        let november = [
            ("Shop", "Mill", 5200.),
            ("Repairs", "Mill", 1400.),
            ("Mill", "Yarn", 2900.),
            ("Mill", "Wages", 2600.),
            ("Mill", "Dyes", 1100.),
        ];
        let december = [
            ("Shop", "Mill", 7900.),
            ("Repairs", "Mill", 900.),
            ("Mill", "Yarn", 4100.),
            ("Mill", "Wages", 2700.),
            ("Mill", "Dyes", 2000.),
        ];
        let ribbons = theme
            .flow_ribbons(november)
            .color("Shop", rgb(0x4f6bff))
            .color("Repairs", rgb(0x2fb3c9))
            .color("Mill", rgb(0xf5ae0a))
            .color("Yarn", rgb(0xff8a5c))
            .color("Wages", rgb(0x8f6bff))
            .color("Dyes", rgb(0x2fb98a))
            .format(|amount| format!("€{amount:.0}"));
        let flows = ribbons.el().h(230.).access_label("Where the money of the mill goes");
        let month = theme.segmented(&["November", "December"], 0, move |ui, month| {
            ribbons.set(ui, if month == 0 { november } else { december });
        });
        div().w_full().flex_col().items_center().gap(18.).child(month).child(flows)
    }
    // end

    /// How much cloth was woven on a day: more in some weeks, and little at a weekend.
    fn metres(day: usize, shift: u32) -> u32 {
        let week = (day / 7) as f32 + 9. * shift as f32;
        let mood = 0.5 + 0.34 * (week * 0.42 + 1.).sin() + 0.2 * (week * 0.17).sin();
        // The year began with a Thursday.
        let rest = if matches!(day % 7, 2 | 3) { 0.5 } else { 0. };
        let luck = ((day * 7919 + 13) % 101) as f32 / 101.;
        ((mood + 0.6 * (luck - 0.5) - rest) * 40.).max(0.) as u32
    }

    pub fn write_all(dir: &Path) {
        for (tone, theme) in tones() {
            let t = &theme;
            type Set = Box<dyn FnMut(&mut Ui, f32)>;
            type Make<'a> = &'a dyn Fn() -> (El, Set);
            let write = |name: &str, size: (f64, f64), make: Make| {
                let name_tone = format!("{name}-{tone}");
                if !wanted(&name_tone) {
                    return;
                }
                let mut set = None;
                let window = open(size, t.background, |ui| {
                    let (el, sets) = make();
                    ui.append(ui.root(), el);
                    set = Some(sets);
                    Box::new(())
                });
                let mut set = set.expect("the page is made");
                play(window, dir, &name_tone, size, act(name).expect("it moves"), |ui, to| set(ui, to));
            };
            let middle = |el: El| div().size_full().flex_col().items_center().justify_center().child(el);
            write("globe", (400., 350.), &|| {
                let globe = orders(t);
                let page = middle(globe.el().size(350.).access_label("Orders for cloth"));
                (page, Box::new(move |ui, to| ordered(ui, &globe, to as usize)))
            });
            write("activity-grid", (680., 220.), &|| {
                let theme = t.clone();
                let page = View::new(0, move |shift: &u32, _: &View<u32>| {
                    div()
                        .size_full()
                        .flex_row()
                        .items_center()
                        .px(28.)
                        .child(year(&theme, (0..365).map(|day| metres(day, *shift))))
                });
                let shown = page.clone();
                (page.el(), Box::new(move |ui, to| shown.update(ui, |shift| *shift = to as u32)))
            });
            write("flow-ribbons", (520., 340.), &|| (middle(money(t)).px(28.), Box::new(|_, _| {})));
        }
    }
}
