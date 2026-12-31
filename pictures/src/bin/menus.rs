//! The pictures of menus in menus, of several selected rows and of rows that are dragged: as `kit.rs`, for an Organza that
//! has them. `cargo run --release --manifest-path pictures/Cargo.toml --features menus --bin menus -- DIR`.

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("usage: menus DIR"));
    std::fs::create_dir_all(&dir).expect("make the folder");
    pictures::write_all(&dir);
}

mod pictures {
    use std::cell::{Cell, RefCell};
    use std::path::Path;
    use std::rc::Rc;

    use organza::{Event, Icon, IconId, Key, KeyModifiers, Menu, MenuItem, Point, Ui, div, icons, point};
    use organza_site_pictures::{open, save, stage, tones};
    use organza_widgets::{Column, Table, Theme, Tree, TreeItem};

    // sample: submenu
    fn view_menu(hidden: &Rc<Cell<bool>>) -> Menu {
        let (turns, shows) = (hidden.clone(), hidden.clone());
        let files = MenuItem::new("Hidden files", move |_: &mut Ui| turns.set(!turns.get()));
        let sort = Menu::new("Sort by")
            .item(MenuItem::new("Name", |_: &mut Ui| println!("by name")).checked_when(|_| true))
            .item(MenuItem::new("Size", |_: &mut Ui| println!("by size")))
            .item(MenuItem::new("Kind", |_: &mut Ui| println!("by kind")));
        Menu::new("View")
            .item(files.checked_when(move |_| shows.get()))
            .item(MenuItem::new("Status bar", |_: &mut Ui| println!("status bar")))
            .separator()
            .submenu(sort)
    }
    // end

    // sample: table-rows
    fn songs(theme: &Theme, names: Vec<(&'static str, &'static str)>, sign: IconId) -> Table {
        let count = names.len();
        let names = Rc::new(RefCell::new(names));
        let moved = names.clone();
        theme
            .table([Column::new("Song", 230.), Column::new("Length", 90.).right()], count, move |row, column| {
                let (name, length) = names.borrow()[row];
                if column == 0 { name.into() } else { length.into() }
            })
            .icon(0, move |_| Some(sign))
            .on_select_rows(|_, rows| println!("{} selected", rows.len()))
            .on_move(move |_, rows, before| {
                let mut names = moved.borrow_mut();
                let at = before - rows.iter().filter(|&&row| row < before).count();
                let taken: Vec<_> = rows.iter().rev().map(|&row| names.remove(row)).collect();
                names.splice(at..at, taken.into_iter().rev());
            })
    }
    // end

    // sample: tree-items
    fn albums(theme: &Theme, folder: IconId, song: IconId) -> Tree {
        let item = |id, name: &str| TreeItem::new(id, name).icon(song);
        let evening = TreeItem::new(1, "Evening").icon(folder).folder().open();
        let evening = evening.child(item(2, "Nocturne")).child(item(3, "Berceuse"));
        let morning = TreeItem::new(4, "Morning").icon(folder).folder();
        theme
            .tree([evening, morning, item(5, "Aubade"), item(6, "Étude")])
            .on_select_items(|_, ids| println!("{} selected", ids.len()))
            .on_move(|_, ids, place| println!("move {ids:?} to {place:?}"))
    }
    // end

    fn press(ui: &mut Ui, pos: Point) {
        ui.dispatch(Event::MouseDown { pos });
        ui.dispatch(Event::MouseUp { pos });
    }

    fn key(name: &str) -> Key {
        Key { name: name.into(), ..Default::default() }
    }

    fn row(ui: &Ui, index: usize) -> Point {
        let row = ui.access_tree().into_iter().find(|node| node.index == Some(index)).expect("a row in view").bounds;
        point(row.x + 70., row.center().y)
    }

    pub fn write_all(dir: &Path) {
        for (tone, theme) in tones() {
            let t = &theme;
            let clear = theme.background;
            let size = (440., 230.);
            let mut app = open(size, clear, |_| Box::new(()));
            let ui = app.ui();
            theme.open_menu(ui, point(40., 34.), view_menu(&Rc::new(Cell::new(true))));
            for name in ["down", "down", "down", "right"] {
                ui.key(&key(name));
                ui.layout();
            }
            (0..30).for_each(|_| app.frame());
            save(&mut app, dir, &format!("submenu-{tone}"), size, None);

            let sign = |ui: &mut Ui, svg: &str| ui.add_icon(Icon::from_svg(svg).expect("a valid icon"));
            let size = (420., 260.);
            let mut app = open(size, clear, |ui| {
                let names = vec![
                    ("Nocturne", "4:31"),
                    ("Berceuse", "5:02"),
                    ("Aubade", "3:18"),
                    ("Étude", "2:40"),
                    ("Barcarolle", "8:12"),
                ];
                let star = sign(ui, icons::STAR);
                let songs = songs(t, names, star);
                stage(ui, songs.el().w(350.).h(210.));
                Box::new(())
            });
            let ui = app.ui();
            // Two are chosen with Shift, and are on their way to another place.
            press(ui, row(ui, 0));
            ui.set_modifiers(KeyModifiers { shift: true, ..Default::default() });
            press(ui, row(ui, 1));
            ui.set_modifiers(KeyModifiers::default());
            carry(ui, 1, 3);
            (0..30).for_each(|_| app.frame());
            save(&mut app, dir, &format!("table-rows-{tone}"), size, None);

            let mut app = open(size, clear, |ui| {
                let (folder, star) = (sign(ui, icons::FOLDER), sign(ui, icons::STAR));
                let tree = albums(t, folder, star);
                stage(ui, div().p(4.).bg(t.surface).rounded(t.radius).child(tree.el().w(270.).h(200.)));
                Box::new(())
            });
            let ui = app.ui();
            press(ui, row(ui, 4));
            ui.set_modifiers(KeyModifiers { shift: true, ..Default::default() });
            press(ui, row(ui, 5));
            ui.set_modifiers(KeyModifiers::default());
            carry(ui, 4, 3);
            (0..30).for_each(|_| app.frame());
            save(&mut app, dir, &format!("tree-items-{tone}"), size, None);
        }
    }

    /// Presses on the row `from` and moves to the row `to` without letting go.
    fn carry(ui: &mut Ui, from: usize, to: usize) {
        let (from, to) = (row(ui, from), row(ui, to));
        ui.dispatch(Event::MouseDown { pos: from });
        for step in 1..=10 {
            let t = step as f32 / 10.;
            ui.dispatch(Event::MouseMove { pos: point(from.x + 30. * t, from.y + (to.y - from.y) * t) });
        }
    }
}
