//! A wall of photos, a pile of notifications and a tour, for an Organza that has them:
//! `cargo run --release --manifest-path pictures/Cargo.toml --features album --bin album -- DIR`. It writes a film of each to
//! `DIR/films` and one frame of it to `DIR/img`, light and dark. What the hand does is in `acts.rs`.

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("usage: album DIR"));
    for part in ["films", "img"] {
        std::fs::create_dir_all(dir.join(part)).expect("make the folder");
    }
    films::write_all(&dir);
}

mod films {
    use std::path::Path;

    use organza::{Color, El, Fit, Icon, IconId, Image, ImageId, Slot, Ui, div, icons, img, rgb, text};
    use organza_site_pictures::{act, cloth, open, play, tones, wanted};
    use organza_widgets::{Notice, NoticePile, Picture, PictureOptions, SidebarItem, Theme, TourOptions, TourStep};

    // sample: photo-wall
    fn wall(theme: &Theme, photos: &[(ImageId, &str, &str)]) -> El {
        let pictures = photos.iter().map(|&(image, name, words)| Picture::new(image, name).words(words));
        let options = PictureOptions { side: 130., wall: true, ..PictureOptions::default() };
        // Room for the photo under the pointer, which comes a little nearer.
        theme.scroll_area(div().flex_col().p(8.).child(theme.picture_grid(pictures, &options)))
    }
    // end

    // sample: notice-pile
    fn pile(theme: &Theme) -> NoticePile {
        // A press on one opens what it is about.
        theme.notice_pile(|ui, news, key| news.remove(ui, key))
    }

    fn tell(ui: &mut Ui, news: &NoticePile, check: IconId, cloth: ImageId, key: u64) {
        let notice = match key {
            1 => Notice::new(1, "The dye is dry").words("Vat 3 is free again").time("9 min").icon(check, GREEN),
            2 => Notice::new(2, "Loom 4 is done").words("40 m, no thread broke").time("2 min").icon(check, GREEN),
            _ => Notice::new(key, "Ada sent a cloth").words("Shall we weave this one?").time("now").picture(cloth),
        };
        news.push(ui, notice);
    }
    // end
    const GREEN: Color = rgb(0x1f8a5b);

    // sample: tour
    fn help(theme: &Theme, looms: &Slot, cloth: &Slot, weave: &Slot) -> El {
        // Each slot is on the part of the page that the step is about: `.slot(&looms)`.
        let (guide, looms, cloth, weave) = (theme.clone(), looms.clone(), cloth.clone(), weave.clone());
        theme.button("Show me around").on_click(move |ui, _| {
            let steps = [
                TourStep::new("Your looms").words("Choose the one to work at.").at(&looms),
                TourStep::new("The pattern").words("This is what it will weave.").at(&cloth),
                TourStep::new("Off it goes").words("Press here, and watch the shuttle.").at(&weave),
            ];
            guide.open_tour(ui, steps, &TourOptions::default(), |_, is_done| println!("saw all: {is_done}"));
        })
    }
    // end

    /// Cloths of several shapes: each with its colours and how high it is for its width.
    const CLOTHS: [(&str, &str, u32, u32, f32); 9] = [
        ("Harbour", "Linen, dyed in March", 0x0f3d5c, 0x8fe3e0, 1.2),
        ("Saffron", "Silk, from vat 2", 0xb4540a, 0xffd36b, 0.7),
        ("Night market", "Organza, 40 m", 0x2a1458, 0xff8ab5, 0.95),
        ("Moss", "Wool, a sample", 0x17402c, 0xbfe08a, 0.75),
        ("Shot blue", "Blue warp, gold weft", 0x2743d6, 0xf5ae0a, 1.2),
        ("Clay", "Linen, unwashed", 0x6b2f22, 0xf2b89a, 0.8),
        ("First snow", "Silk, undyed", 0x8fa3c8, 0xf6f8ff, 1.05),
        ("Plum", "Organza, 12 m", 0x3f0f3a, 0xd9a0e8, 0.7),
        ("Lagoon", "Silk, from vat 5", 0x064a4f, 0x9ff0c8, 1.),
    ];

    /// The upper part of a cloth, `high` times as high as it is wide.
    fn piece(warp: u32, weft: u32, high: f32, seed: f32) -> Image {
        let whole = cloth(warp, weft, seed);
        let rows = ((whole.width as f32 * high) as u32).min(whole.height);
        let pixels = whole.pixels[..(whole.width * rows * 4) as usize].to_vec();
        Image::new(whole.width, rows, pixels).expect("as many pixels as the size says")
    }

    pub fn write_all(dir: &Path) {
        for (tone, theme) in tones() {
            let t = &theme;
            type Set = Box<dyn FnMut(&mut Ui, f32)>;
            type Make<'a> = &'a dyn Fn(&mut Ui) -> (El, Set);
            let write = |name: &str, size: (f64, f64), make: Make| {
                let name_tone = format!("{name}-{tone}");
                if !wanted(&name_tone) {
                    return;
                }
                let mut set = None;
                let window = open(size, t.background, |ui| {
                    let (el, sets) = make(ui);
                    ui.append(ui.root(), el);
                    set = Some(sets);
                    Box::new(())
                });
                let mut set = set.expect("the page is made");
                play(window, dir, &name_tone, size, act(name).expect("it moves"), |ui, to| set(ui, to));
            };
            write("photo-wall", (640., 420.), &|ui| {
                let photo =
                    |(i, (name, words, warp, weft, high)): (usize, (&'static str, &'static str, u32, u32, f32))| {
                        (ui.add_image(piece(warp, weft, high, i as f32 * 1.7 + 0.8)), name, words)
                    };
                let photos: Vec<_> = CLOTHS.into_iter().enumerate().map(photo).collect();
                let page = div().size_full().flex_col().px(16.).pt(16.).child(wall(t, &photos).flex_1().min_h_0());
                (page, Box::new(|_, _| {}))
            });
            write("notice-pile", (440., 330.), &|ui| {
                let check = ui.add_icon(Icon::from_svg(icons::CHECK).expect("a valid icon"));
                let shot = ui.add_image(cloth(0x2743d6, 0xf5ae0a, 6.6));
                let news = pile(t);
                let page = div().size_full().flex_col().items_center().pt(40.).child(news.el().w(330.));
                (page, Box::new(move |ui, to| tell(ui, &news, check, shot, to as u64)))
            });
            write("tour", (640., 420.), &|ui| {
                let shot = ui.add_image(cloth(0x2743d6, 0xf5ae0a, 2.4));
                let (looms, pattern, weave) = <(Slot, Slot, Slot)>::default();
                let list = t.sidebar(["Loom 1", "Loom 2", "Loom 3", "Loom 4"].map(SidebarItem::new), 1, |_, _| {});
                let head = div().flex_row().justify_between();
                let head = head.child(help(t, &looms, &pattern, &weave)).child(t.primary_button("Weave").slot(&weave));
                let picture = img(shot).object_fit(Fit::Cover).rounded(12.).h(150.).w_full().slot(&pattern);
                let side = div().w(150.).flex_shrink_0().flex_col();
                let side = side.child(list.w_full().p(0.).bg(Color::TRANSPARENT).rounded(8.).slot(&looms));
                let share =
                    div().flex_col().gap(10.).child(text("26 of 40 m").text_color(t.text)).child(t.progress(0.65).w_full());
                let main = div().flex_1().min_w_0().flex_col().gap(16.).child(head).child(picture).child(share);
                let page = div().size_full().flex_row().gap(24.).p(24.).child(side).child(main);
                (page, Box::new(|_, _| {}))
            });
        }
    }
}
