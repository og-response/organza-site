//! The boards to work on, for an Organza that has them:
//! `cargo run --release --manifest-path pictures/Cargo.toml --features boards --bin boards -- DIR`. It writes a film of each
//! to `DIR/films` and one frame of it to `DIR/img`, light and dark. What the hand does is in `acts.rs`.

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("usage: boards DIR"));
    for part in ["films", "img"] {
        std::fs::create_dir_all(dir.join(part)).expect("make the folder");
    }
    films::write_all(&dir);
}

mod films {
    use std::path::Path;

    use organza::{El, FONT_SEMIBOLD, div, point, text};
    use organza_site_pictures::{act, open, play, tones, wanted};
    use organza_widgets::{
        BoardCard, BoardColumn, BoardOptions, CalendarOptions, Date, GraphLayout, GraphLink, GraphNode, PlanSpan, PlanTask, Theme,
    };

    // sample: board
    fn orders(theme: &Theme) -> El {
        let columns = [
            BoardColumn::new("Ordered"),
            BoardColumn::new("On the loom").most(2).tint(theme.accent),
            BoardColumn::new("Sent").tint(theme.focus),
        ];
        let cards = ["Blue for Ada", "Gold for Grace", "A sail for Alan", "Two scarves", "A curtain", "Ribbon, 40 m"];
        let cards = cards.map(|name| BoardCard::new(name, text(name)));
        // For each column the places of its cards in the list above. Keep them when a card has moved.
        let layout = vec![vec![0, 1, 2], vec![3], vec![4, 5]];
        let options = BoardOptions { width: 150., ..Default::default() };
        theme.board(columns, cards, layout, &options, |_, layout| println!("{layout:?}"))
    }
    // end

    // sample: node-graph
    fn weaving(theme: &Theme) -> El {
        let step = |name: &str, words: &str| {
            let words = text(words).text_size(12.).text_color(theme.muted);
            div().flex_col().gap(2.).child(text(name).font_weight(FONT_SEMIBOLD)).child(words)
        };
        let nodes = [
            GraphNode::new(1, "Warp", step("Warp", "Blue, 40 m")).inputs(0).flows(true),
            GraphNode::new(2, "Weft", step("Weft", "Gold, 60 m")).inputs(0).flows(true),
            GraphNode::new(3, "Loom", step("Loom", "Plain weave")).inputs(2),
            GraphNode::new(4, "Scarf", step("Scarf", "Two of them")).outputs(0),
            GraphNode::new(5, "Sail", step("Sail", "One, large")).outputs(0),
        ];
        let places = [(0., 0.), (0., 110.), (180., 55.), (380., 0.), (380., 110.)];
        let places = (1..).zip(places.map(|(x, y)| point(x, y)));
        let links = [GraphLink::new(1, 3), GraphLink::new(2, 3).input(1), GraphLink::new(3, 4)];
        let layout = GraphLayout::new(places).links(links);
        theme.node_graph(nodes, layout, &Default::default(), |_, layout| println!("{:?}", layout.links))
    }
    // end

    // sample: day-plan
    fn weeks(theme: &Theme, monday: Date) -> El {
        let tasks = [
            PlanTask::new(1, "Dye the thread").done(0.7),
            PlanTask::new(2, "Set up the loom").color(theme.focus).after(1),
            PlanTask::new(3, "Weave the sail").after(2),
            PlanTask::new(4, "Send it"),
        ];
        let day = |days| monday.plus_days(days);
        let spans = vec![PlanSpan::new(1, day(0), 3), PlanSpan::new(2, day(3), 3), PlanSpan::new(3, day(7), 4)];
        let options = CalendarOptions { today: Some(day(2)), ..Default::default() };
        theme.day_plan(monday, 14, tasks, spans, &options, |_, spans| println!("{spans:?}"))
    }
    // end

    pub fn write_all(dir: &Path) {
        let monday = Date::new(2027, 1, 4).expect("a Monday");
        for (tone, theme) in tones() {
            let write = |name: &str, size: (f64, f64), page: El| {
                let name_tone = format!("{name}-{tone}");
                if !wanted(&name_tone) {
                    return;
                }
                let page = div().size_full().flex_col().text_color(theme.text).child(page);
                let window = open(size, theme.background, |ui| {
                    ui.append(ui.root(), page);
                    Box::new(())
                });
                play(window, dir, &name_tone, size, act(name).expect("it moves"), |_, _| {});
            };
            write("board", (600., 330.), div().flex_1().p(24.).flex_col().child(orders(&theme).flex_1()));
            write("node-graph", (600., 330.), weaving(&theme).flex_1());
            let plan = weeks(&theme, monday).flex_1();
            write("day-plan", (640., 320.), div().flex_1().p(16.).bg(theme.surface).flex_col().child(plan));
        }
    }
}
