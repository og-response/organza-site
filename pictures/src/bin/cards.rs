//! The cards of a dashboard and what lies on them, for an Organza that has them:
//! `cargo run --release --manifest-path pictures/Cargo.toml --features cards --bin cards -- DIR`. It writes a film of each to
//! `DIR/films` and its first frame to `DIR/img`, light and dark. What the hand does is in `acts.rs`.

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("usage: cards DIR"));
    for part in ["films", "img"] {
        std::fs::create_dir_all(dir.join(part)).expect("make the folder");
    }
    films::write_all(&dir);
}

mod films {
    use std::cell::Cell;
    use std::path::Path;
    use std::time::Duration;

    use organza::{
        El, FONT_SEMIBOLD, Icon, IconId, Image, ImageId, NodeId, Rect, Ui, div, icon, icons, point, rgb, text,
    };
    use organza_site_pictures::{act, open, play, save, stage, tones, wanted};
    use organza_widgets::{CalendarOptions, Date, Eyes, PulseLine, RoutePlan, Theme, Tone, Value};

    // sample: soft-card
    fn steps(theme: &Theme, count: &Value<f64>, share: &Value<f32>) -> El {
        let number = theme.rolling_number(count, |n| format!("{n:.0}")).text_size(26.).font_weight(FONT_SEMIBOLD);
        theme
            .soft_card()
            .child(text("Steps today").text_color(theme.muted))
            .child(number.text_color(theme.text))
            .child(theme.progress(share).w_full().access_label("Share of 10,000 steps"))
    }
    // end

    // sample: progress-ring
    fn disk(theme: &Theme) -> El {
        let (used, percent) = (Value::new(0.72_f32), Value::new(72.));
        let number = theme.rolling_number(&percent, |n| format!("{n:.0}%")).font_weight(FONT_SEMIBOLD);
        let ring = theme.progress_ring(&used).size(84.).access_label("Disk in use");
        let clean = theme.button("Clean up").on_click(move |ui, _| {
            let share = if used.get() > 0.5 { 0.38 } else { 0.72 };
            used.set(ui, share);
            percent.set(ui, f64::from(share * 100.).round());
        });
        let title = text("Disk").font_weight(FONT_SEMIBOLD).text_color(theme.text);
        let words = div().flex_col().items_start().gap(10.).child(title).child(clean);
        let ring = ring.child(number.text_color(theme.text));
        theme.soft_card().flex_row().items_center().gap(20.).child(ring).child(words)
    }
    // end

    // sample: dial
    fn heating(theme: &Theme) -> El {
        let warm = Value::new(21.);
        let number = theme.rolling_number(&warm, |n| format!("{n:.1}°")).text_size(28.).font_weight(FONT_SEMIBOLD);
        let dial = theme.dial(21., 14. ..=28., 0.5, move |ui, to| warm.set(ui, to.into()));
        let words = div().flex_col().items_center().child(number.text_color(theme.text));
        let words = words.child(text("Kitchen").text_color(theme.muted));
        let dial = dial.access_label("Heating in the kitchen").child(words);
        // The scale is open at its foot, where the card may end.
        theme.soft_card().items_center().child(div().h(146.).child(dial))
    }
    // end

    // sample: level
    fn levels(theme: &Theme, sound: IconId, sun: IconId) -> El {
        let volume = theme.level(sound, 0.35, |_, to| println!("volume {to:.2}"));
        let light = theme.level(sun, 0.7, |_, to| println!("light {to:.2}"));
        theme
            .soft_card()
            .flex_row()
            .justify_center()
            .gap(16.)
            .child(volume.access_label("Volume"))
            .child(light.access_label("Light"))
    }
    // end

    // sample: round-toggle
    fn switches(theme: &Theme, [network, bell, night, flight]: [IconId; 4]) -> El {
        let toggle = |picture, name: &'static str, on| {
            theme.round_toggle(picture, name, on, move |_, on| println!("{name}: {on}"))
        };
        theme
            .soft_card()
            .flex_row()
            .justify_center()
            .child(toggle(network, "Network", true))
            .child(toggle(bell, "Bell", false))
            .child(toggle(night, "Night", true))
            .child(toggle(flight, "Flight mode", false))
    }
    // end

    // sample: play-button
    fn sending(theme: &Theme, done: &Value<f32>, runs: &Value<bool>) -> El {
        // While `runs` is on, the app sends the next file and sets `done`.
        let button = theme.play_button("Send", runs, |_, on| println!("sends: {on}"));
        let title = text("Sending 25 photos").font_weight(FONT_SEMIBOLD).text_color(theme.text);
        let bar = theme.progress(done).w_full().access_label("Sent");
        let words = div().flex_1().min_w_0().flex_col().gap(10.).child(title).child(bar);
        theme.soft_card().flex_row().items_center().gap(16.).child(words).child(button)
    }
    // end

    // sample: waveform
    fn message(theme: &Theme, levels: Vec<f32>, place: &Value<f32>, plays: &Value<bool>) -> El {
        // While the sound plays, the app sets `place`, from 0 to 1.
        let button = theme.play_button("Play", plays, |_, on| println!("plays: {on}"));
        let wave = theme.waveform(levels, place, |_, to| println!("goes on at {to:.2}"));
        let title = text("Ada, just now").font_weight(FONT_SEMIBOLD).text_color(theme.text);
        let wave = wave.access_label("Place in the message");
        let words = div().flex_1().min_w_0().flex_col().gap(6.).child(title).child(wave);
        theme.soft_card().flex_row().items_center().gap(16.).child(button).child(words)
    }
    // end

    // sample: sparkline
    fn readers(theme: &Theme, weeks: [Vec<f32>; 3]) -> El {
        let (count, line) = (Value::new(1240.), Value::new(weeks[0].clone()));
        let number = theme.rolling_number(&count, |n| format!("{n:.0}")).text_size(26.).font_weight(FONT_SEMIBOLD);
        let words = div().flex_col().child(text("Readers").text_color(theme.muted));
        let words = words.child(number.text_color(theme.text));
        let line_now = theme.sparkline(&line).access_label("Readers, rising");
        let choice = theme.segmented(&["7 days", "14 days", "30 days"], 0, move |ui, k| {
            count.set(ui, [1240., 2875., 6310.][k]);
            line.set(ui, weeks[k].clone());
        });
        let head = div().flex_row().justify_between().items_start().child(words);
        theme.soft_card().child(head.child(theme.badge("+12.5%", Tone::Success))).child(line_now).child(choice)
    }
    // end

    // sample: dot-columns
    fn sales(theme: &Theme, may: Vec<f32>, june: Vec<f32>) -> El {
        let (grown, days) = (Value::new(24.), Value::new(may.clone()));
        let number = theme.rolling_number(&grown, |n| format!("+{n:.0}%")).text_size(26.).font_weight(FONT_SEMIBOLD);
        let words = div().flex_col().child(text("Sales").text_color(theme.muted));
        let words = words.child(number.text_color(theme.text));
        // The days 21 to 27 are this week.
        let columns = theme.dot_columns(&days, 21..28).access_label("Sales on each day of five weeks");
        let choice = theme.segmented(&["May", "June"], 0, move |ui, k| {
            grown.set(ui, [24., 31.][k]);
            days.set(ui, [&may, &june][k].clone());
        });
        let head = div().flex_row().justify_between().items_center().child(words).child(choice);
        theme.soft_card().child(head).child(columns)
    }
    // end

    // sample: pick-bars
    fn walks(theme: &Theme) -> El {
        const DAYS: [(&str, f32); 7] =
            [("Mo", 34.), ("Tu", 43.), ("We", 50.), ("Th", 32.), ("Fr", 19.), ("Sa", 28.), ("Su", 12.)];
        let shown = Value::new(50.);
        let number = theme.rolling_number(&shown, |n| format!("{n:.0} min")).text_size(26.).font_weight(FONT_SEMIBOLD);
        let bars = theme.pick_bars(&DAYS, 2, move |ui, k| shown.set(ui, DAYS[k].1.into()));
        let words = div().flex_col().child(text("On foot").text_color(theme.muted));
        let words = words.child(number.text_color(theme.text));
        theme.soft_card().child(words).child(bars.access_label("The days of the week"))
    }
    // end

    // sample: pulse-line
    fn heart(theme: &Theme, rate: &Value<f64>, sign: IconId) -> (El, PulseLine) {
        let line = theme.pulse_line(150, -0.5..=1.1);
        let number = theme.rolling_number(rate, |n| format!("{n:.0}")).text_size(26.).font_weight(FONT_SEMIBOLD);
        let title = text("Heart rate").font_weight(FONT_SEMIBOLD).text_color(theme.text);
        let head = div().flex_row().items_center().gap(8.);
        let head = head.child(icon(sign).size(18.).text_color(theme.accent)).child(title);
        let trace = div().flex_1().min_w_0().child(line.el().access_label("The last five seconds"));
        let foot = div().flex_row().items_center().gap(16.).child(number.text_color(theme.text)).child(trace);
        // The app keeps `line`, and calls `line.push(ui, value)` for each value that comes.
        (theme.soft_card().gap(4.).child(head).child(foot), line)
    }
    // end

    // sample: day-strip
    fn table_for_two(theme: &Theme) -> El {
        let first = Date::new(2027, 6, 7).expect("a day");
        let options = CalendarOptions { today: Some(first.plus_days(1)), ..Default::default() };
        let days = theme.day_strip(first, 5, 2, &options, move |_, k| println!("{:?}", first.plus_days(k as i64)));
        let title = text("A table in June").font_weight(FONT_SEMIBOLD).text_color(theme.text);
        theme.soft_card().child(title).child(days)
    }
    // end

    // sample: countdown
    fn start(theme: &Theme) -> El {
        let left = Duration::from_secs(2 * 3600 + 14 * 60 + 3);
        let time = theme.countdown(left, |_| println!("it starts")).text_size(20.);
        let title = text("The loom starts in").text_color(theme.muted);
        theme.soft_card().items_center().child(title).child(time)
    }
    // end

    // sample: avatar-group
    fn team(theme: &Theme, [ada, bo, cleo, dan]: [ImageId; 4]) -> El {
        let people = [
            ("Ada Byron", Some(ada)),
            ("Bo Lind", Some(bo)),
            ("Cleo Ray", Some(cleo)),
            ("Dan Oz", Some(dan)),
            ("Eve Sun", None),
            ("Finn Ek", None),
        ];
        let invite = theme.button("Invite").on_click(|_, _| println!("invite"));
        let row = theme.soft_card().flex_row().items_center().justify_between();
        row.child(theme.avatar_group(&people, 4)).child(invite)
    }
    // end

    // sample: journey
    fn flight(theme: &Theme, place: &Value<f32>, plane: IconId) -> El {
        // As the flight goes on: `place.set(ui, share_of_the_way)`.
        let way = theme.journey(place, icon(plane).size(20.)).access_label("The flight from Baku to Istanbul");
        let town = |code: &str, name: &str| {
            let code = text(code).font_weight(FONT_SEMIBOLD).text_color(theme.text);
            div().flex_col().child(code).child(text(name).text_color(theme.muted))
        };
        let towns = div().flex_row().justify_between();
        let towns = towns.child(town("GYD", "Baku")).child(town("IST", "Istanbul").items_end());
        theme.soft_card().gap(4.).child(way).child(towns)
    }
    // end

    // sample: route-map
    fn ride(theme: &Theme, place: &Value<f32>, minutes: &Value<f64>) -> El {
        let mut plan = RoutePlan {
            parks: vec![Rect::new(76., -150., 100., 96.)],
            water: vec![(vec![point(-420., -90.), point(60., -262.), point(700., -430.)], 34.)],
            route: vec![point(28., 60.), point(22., -128.), point(204., -133.), point(192., -375.)],
            ..Default::default()
        };
        for i in -5..12 {
            let (at, wide) = (i as f32 * 62., if i % 3 == 0 { 16. } else { 9. });
            plan.streets.push((vec![point(at, -900.), point(at + 40., 500.)], wide));
            plan.streets.push((vec![point(-500., at - 300.), point(900., at - 340.)], wide));
        }
        // As the ride goes on: `place.set(ui, share_of_the_way)`.
        let map = theme.route_map(plan, place).access_label("The ride home");
        let left = theme.rolling_number(minutes, |n| format!("{n:.0} min")).font_weight(FONT_SEMIBOLD);
        let title = text("Home on Park Lane").font_weight(FONT_SEMIBOLD).text_color(theme.text);
        let words = div().flex_row().items_center().justify_between().child(title).child(left.text_color(theme.text));
        theme.soft_card().child(map).child(words)
    }
    // end

    // sample: eyes
    fn hello(theme: &Theme) -> (El, Eyes) {
        let eyes = theme.eyes();
        let button = theme.primary_button("Say hello").gap(12.).h(52.).px(24.).child(eyes.el()).on_click({
            let eyes = eyes.clone();
            move |ui, _| eyes.blink(ui)
        });
        // The page has them follow the pointer: `page.on_move(move |ui, _, _| eyes.look(ui))`.
        (button, eyes)
    }
    // end

    /// The icons and pictures of the cards.
    struct Kit {
        network: IconId,
        bell: IconId,
        night: IconId,
        plane: IconId,
        sound: IconId,
        sun: IconId,
        heart: IconId,
        faces: [ImageId; 4],
    }

    impl Kit {
        fn new(ui: &mut Ui) -> Kit {
            let mut add = |shape: &str| {
                let line =
                    r#"fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round""#;
                let svg = if shape.starts_with("<svg") {
                    shape.to_string()
                } else {
                    format!(r#"<svg viewBox="0 0 24 24">{}</svg>"#, shape.replace("LINE", line))
                };
                ui.add_icon(Icon::from_svg(&svg).expect("a valid icon"))
            };
            Kit {
                network: add(icons::WIFI),
                heart: add(icons::HEART),
                bell: add(r#"<path LINE d="M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 2h-15z"/><path LINE d="M10.5 21.5h3"/>"#),
                night: add(r#"<path d="M20 14.5A8.5 8.5 0 0 1 9.5 4a8.5 8.5 0 1 0 10.5 10.5z"/>"#),
                plane: add(
                    r#"<path d="M22 12c0-1-1-1.7-2.2-1.7H15L9.5 2.5H7.3L9.8 10.3H5.5L3.7 8H2l1.2 4L2 16h1.7l1.8-2.3h4.3L7.3 21.5h2.2L15 13.7h4.8C21 13.7 22 13 22 12z"/>"#,
                ),
                sound: add(
                    r#"<path d="M3 9.5h3.5L12 5v14l-5.5-4.5H3z"/><path LINE d="M15.5 9a4.2 4.2 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11"/>"#,
                ),
                sun: add(
                    r#"<circle cx="12" cy="12" r="4.2"/><path LINE d="M12 2.5v2M12 19.5v2M2.5 12h2M19.5 12h2M5.3 5.3l1.4 1.4M17.3 17.3l1.4 1.4M5.3 18.7l1.4-1.4M17.3 6.7l1.4-1.4"/>"#,
                ),
                faces: [0, 1, 2, 3].map(|k| ui.add_image(portrait(k))),
            }
        }
    }

    /// Somebody with hair and a shirt, drawn from a few circles.
    fn portrait(k: usize) -> Image {
        // The wall, the shirt, the skin and the hair, and how far the hair comes down.
        const PEOPLE: [([u32; 4], f32); 4] = [
            ([0xffd98a, 0x2743d6, 0xf0b88f, 0x3a2318], 1.),
            ([0xb9c8f6, 0xf5ae0a, 0x8a5a3c, 0x1b1512], 0.),
            ([0xf6e2b0, 0x16235f, 0xf6d0b1, 0xb5532a], 1.),
            ([0xd3dbf6, 0x5561a0, 0xc98d62, 0x4a4540], 0.),
        ];
        const SIDE: usize = 96;
        let (inks, long) = PEOPLE[k];
        let [wall, shirt, skin, hair] = inks.map(rgb);
        let mut pixels = Vec::with_capacity(SIDE * SIDE * 4);
        for i in 0..SIDE * SIDE {
            let (x, y) = ((i % SIDE) as f32 + 0.5, (i / SIDE) as f32 + 0.5);
            // How much of the pixel is in the ellipse.
            let within = |cx: f32, cy: f32, rx: f32, ry: f32| {
                let away = ((x - cx) / rx).hypot((y - cy) / ry);
                ((1. - away) * rx.min(ry) + 0.5).clamp(0., 1.)
            };
            let color = wall
                .lerp(hair, within(48., 46., 23., 25. + 14. * long) * long)
                .lerp(skin, within(48., 66., 8., 14.))
                .lerp(shirt, within(48., 100., 34., 27.))
                .lerp(hair, within(48., 37., 20., 20.))
                .lerp(skin, within(48., 47., 16.5, 19.))
                .lerp(hair, within(48. - 9. * long, 27., 21., 10.));
            pixels.extend([color.r, color.g, color.b, 1.].map(|v| (v * 255.).round() as u8));
        }
        Image::new(SIDE as u32, SIDE as u32, pixels).expect("a picture")
    }

    /// Calls `f` every `wait` as long as `el` is on the page.
    fn every(el: El, wait: Duration, f: impl FnMut(&mut Ui) + 'static) -> El {
        fn again(ui: &mut Ui, id: NodeId, wait: Duration, mut f: impl FnMut(&mut Ui) + 'static) {
            f(ui);
            ui.after(id, wait, move |ui, id| again(ui, id, wait, f));
        }
        let mut f = Some(f);
        el.animate(Duration::ZERO, move |ui, id, _| {
            if let Some(f) = f.take() {
                again(ui, id, wait, f);
            }
        })
    }

    const FRAME: Duration = Duration::from_millis(33);

    /// How far the line of a heart is from its rest at the share `x` of a beat.
    fn beat(x: f32) -> f32 {
        [(0.18, 0.03, 0.14), (0.3, 0.012, -0.16), (0.335, 0.014, 1.), (0.375, 0.014, -0.34), (0.56, 0.05, 0.24)]
            .iter()
            .map(|(at, wide, high)| high * (-((x - at) / wide).powi(2)).exp())
            .sum()
    }

    fn beating(theme: &Theme, sign: IconId) -> El {
        const BEAT: u32 = 27;
        let rate = Value::new(71.);
        let (card, line) = heart(theme, &rate, sign);
        let step = Cell::new(0u32);
        every(card, FRAME, move |ui| {
            // A line that has run for a while when the film begins.
            let first = if step.get() == 0 { 130 } else { 1 };
            for _ in 0..first {
                line.push(ui, beat((step.get() % BEAT) as f32 / BEAT as f32));
                step.set(step.get() + 1);
            }
            if first == 1 && step.get().is_multiple_of(BEAT) {
                rate.set(ui, [68., 69., 71., 70., 67.][(step.get() / BEAT) as usize / 2 % 5]);
            }
        })
    }

    fn speaking(theme: &Theme, at: f32, pace: f32, plays: bool) -> El {
        let loud = |i: usize| {
            let x = i as f32 / 120.;
            let word = (x * 17.).sin().abs() * (x * std::f32::consts::PI).sin().powf(0.4);
            (word * (0.45 + 0.55 * (i as f32 * 2.4).sin().abs())).clamp(0.05, 1.)
        };
        let (place, plays) = (Value::new(at), Value::new(plays));
        let card = message(theme, (0..120).map(loud).collect(), &place, &plays);
        every(card, FRAME, move |ui| {
            if plays.get() {
                place.set(ui, (place.get() + pace).min(1.));
            }
        })
    }

    fn uploading(theme: &Theme) -> El {
        let (done, runs) = (Value::new(0.12), Value::new(true));
        let card = sending(theme, &done, &runs);
        every(card, FRAME, move |ui| {
            if runs.get() {
                done.set(ui, (done.get() + 0.006).min(1.));
            }
        })
    }

    /// Sets the minutes of a way of nine that are left at the share `now`, once for each.
    fn count_down(ui: &mut Ui, minutes: &Value<f64>, now: f32) {
        let left = f64::from((9. * (1. - now)).ceil());
        if left != minutes.get() {
            minutes.set(ui, left);
        }
    }

    fn months() -> [Vec<f32>; 2] {
        [0., 1.].map(|k: f32| {
            let day = |i: usize| {
                let x = i as f32;
                let week = 1. - ((x + 3. * k) % 7. - 3.).abs() / 3.6;
                (week * (0.5 + 0.5 * (x * 0.19 + 2. * k).sin().abs()) + 0.12 * (x * 5.1 + k).sin()).max(0.)
            };
            (0..35).map(day).collect()
        })
    }

    fn weeks() -> [Vec<f32>; 3] {
        [0., 1., 2.].map(|k: f32| {
            let at = |i: usize| {
                let x = i as f32;
                x * (0.5 + 0.12 * k) + 2.6 * (x * (0.9 - 0.2 * k) + k).sin() + 1.4 * (x * 2.3 + 2. * k).cos()
            };
            (0..16).map(at).collect()
        })
    }

    /// The board: the cards of the samples side by side.
    fn board(theme: &Theme, kit: &Kit, place: &Value<f32>, minutes: &Value<f64>) -> El {
        let column = |cards: Vec<El>| div().flex_1().min_w_0().flex_col().justify_between().children(cards);
        let [may, june] = months();
        let (count, share) = (Value::new(8240.), Value::new(0.824));
        // Two of them have the other thread of the site.
        let other = &Theme { accent: theme.focus, ..theme.clone() };
        let (place, minutes) = (place.clone(), minutes.clone());
        let way = every(ride(theme, &place, &minutes), FRAME, move |ui| {
            let now = (place.get() + 0.0035).min(1.);
            place.set(ui, now);
            count_down(ui, &minutes, now);
        });
        div()
            .size_full()
            .flex_row()
            .gap(20.)
            .p(28.)
            .child(column(vec![way, disk(theme), speaking(theme, 0.2, 0.0026, true)]))
            .child(column(vec![sales(theme, may, june), heating(other), team(theme, kit.faces)]))
            .child(column(vec![table_for_two(theme), beating(other, kit.heart), steps(theme, &count, &share), {
                switches(theme, [kit.network, kit.bell, kit.night, kit.plane])
            }]))
    }

    pub fn write_all(dir: &Path) {
        for (tone, theme) in tones() {
            let t = &theme;
            // `make` gets the numbers that the app itself sets: how far it is, and the minutes that are left.
            type Make<'a> = &'a dyn Fn(&Kit, &Value<f32>, &Value<f64>) -> El;
            let write = |name: &str, size: (f64, f64), wide: f32, make: Make| {
                let name_tone = format!("{name}-{tone}");
                if !wanted(&name_tone) {
                    return;
                }
                let (place, minutes) = (Value::new(0.05), Value::new(9.));
                let mut app = open(size, t.background, |ui| {
                    let kit = Kit::new(ui);
                    let el = make(&kit, &place, &minutes);
                    if wide > 0. {
                        stage(ui, div().w(wide).flex_col().child(el));
                    } else {
                        ui.append(ui.root(), el);
                    }
                    Box::new(())
                });
                save(&mut app, &dir.join("img"), &name_tone, size, None);
                let steps = act(name).expect("it moves");
                play(app, dir, &name_tone, size, steps, |ui, now| {
                    place.set(ui, 0.05 + 0.95 * now);
                    count_down(ui, &minutes, now);
                });
            };
            write("soft-card", (960., 640.), 0., &|kit, place, minutes| board(t, kit, place, minutes));
            write("progress-ring", (400., 200.), 300., &|_, _, _| disk(t));
            write("dial", (400., 260.), 280., &|_, _, _| heating(t));
            write("level", (400., 270.), 240., &|kit, _, _| levels(t, kit.sound, kit.sun));
            let four = |kit: &Kit| [kit.network, kit.bell, kit.night, kit.plane];
            write("round-toggle", (400., 170.), 310., &|kit, _, _| switches(t, four(kit)));
            write("play-button", (400., 170.), 320., &|_, _, _| uploading(t));
            write("waveform", (400., 170.), 320., &|_, _, _| speaking(t, 0., 0.0055, false));
            write("sparkline", (400., 320.), 320., &|_, _, _| readers(t, weeks()));
            let [may, june] = months();
            write("dot-columns", (400., 260.), 320., &|_, _, _| sales(t, may.clone(), june.clone()));
            write("pick-bars", (400., 310.), 320., &|_, _, _| walks(t));
            write("pulse-line", (400., 200.), 320., &|kit, _, _| beating(t, kit.heart));
            write("day-strip", (400., 220.), 340., &|_, _, _| table_for_two(t));
            write("countdown", (400., 180.), 280., &|_, _, _| start(t));
            write("avatar-group", (400., 150.), 320., &|kit, _, _| team(t, kit.faces));
            write("journey", (400., 210.), 320., &|kit, place, _| flight(t, place, kit.plane));
            write("route-map", (400., 310.), 320., &|_, place, minutes| ride(t, place, minutes));
            write("eyes", (400., 160.), 0., &|_, _, _| {
                let (button, eyes) = hello(t);
                let page = div().size_full().flex_col().items_center().justify_center().child(button);
                page.on_move(move |ui, _, _| eyes.look(ui))
            });
        }
    }
}
