//! What the programs that draw the newer pictures and the films of the site share. They run on macOS and on Linux, and
//! hand their pixels to `ffmpeg`, which has to be installed. The pictures on the site come from macOS, for its font.

use std::cell::Cell;
use std::f32::consts::TAU;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use organza::{
    App, Color, EditCommand, El, Event, FONT_SEMIBOLD, Image, Motion, NodeId, Point, Ui, div, point, rgb, text,
};
use organza_desktop::{Headless, WindowOptions};
use organza_widgets::Theme;

mod acts;
pub use acts::act;

/// The theme of the site by day.
pub fn light() -> Theme {
    Theme {
        background: rgb(0xeef2fc),
        surface: rgb(0xffffff),
        border: rgb(0xc3cdee),
        text: rgb(0x16235f),
        muted: rgb(0x5561a0),
        accent: rgb(0x2743d6),
        hover: rgb(0xe6ebfb),
        pressed: rgb(0xd3dbf6),
        focus: rgb(0xf5ae0a),
        radius: 8.,
        ..Theme::light()
    }
}

/// The theme of the site by night.
pub fn dark() -> Theme {
    Theme {
        background: rgb(0x151e4d),
        surface: rgb(0x1f2a63),
        border: rgb(0x44519a),
        text: rgb(0xeaefff),
        muted: rgb(0xa3aedf),
        accent: rgb(0xffc23d),
        on_accent: rgb(0x16235f),
        hover: rgb(0x2b377a),
        pressed: rgb(0x3a478f),
        focus: rgb(0x8fa2ff),
        radius: 8.,
        ..Theme::dark()
    }
}

/// Both of them, with the ends of the names of their pictures.
pub fn tones() -> [(&'static str, Theme); 2] {
    [("light", light()), ("dark", dark())]
}

/// A page with `el` in its middle.
pub fn stage(ui: &mut Ui, el: El) {
    let page = div().size_full().flex_col().items_center().justify_center().child(el);
    ui.append(ui.root(), page);
}

/// A cloth of two colours in folds, thread by thread. `seed` says where the folds are.
pub fn cloth(warp: u32, weft: u32, seed: f32) -> Image {
    const SIZE: (u32, u32) = (420, 520);
    let parts = |color: u32| [16, 8, 0].map(|by| (color >> by & 0xff) as f32);
    let (warp, weft) = (parts(warp), parts(weft));
    let mut pixels = Vec::with_capacity((SIZE.0 * SIZE.1 * 4) as usize);
    for y in 0..SIZE.1 {
        for x in 0..SIZE.0 {
            let (u, v) = (x as f32 / SIZE.0 as f32, y as f32 / SIZE.1 as f32);
            let bend = (v * 2.3 + seed).sin() * 0.16 + (v * 5.1 + seed * 2.).sin() * 0.04;
            let fold = ((u + bend) * TAU * (2.4 + 0.5 * seed.sin()) + v * 1.7 + seed * 3.).sin();
            let ripple = ((u + bend) * 23. + v * 6. + seed).sin() * 0.3;
            // One side of a fold shows the warp and the other the weft, and its ridge catches the light.
            let turn = (0.5 + 0.5 * (fold + ripple)).clamp(0., 1.);
            let light = 0.66 + 0.34 * turn + 0.2 * (1. - (turn - 0.8).abs() * 5.).max(0.).powi(2);
            let thread = if (x / 2 + y / 2) % 2 == 0 { 1.035 } else { 0.965 };
            // Darker at the foot, where the name stands.
            let foot = 1. - 0.55 * ((v - 0.6) / 0.4).clamp(0., 1.);
            let at = turn * turn * (3. - 2. * turn);
            for i in 0..3 {
                let color = warp[i] + (weft[i] - warp[i]) * at;
                pixels.push((color * light * thread * foot).clamp(0., 255.) as u8);
            }
            pixels.push(255);
        }
    }
    Image::new(SIZE.0, SIZE.1, pixels).expect("as many pixels as the size says")
}

/// An app without a window whose page `build` makes, with two pixels to a point.
pub fn open(size: (f64, f64), clear: Color, build: impl FnOnce(&mut Ui) -> Box<dyn App>) -> Headless {
    let options = WindowOptions { width: size.0, height: size.1, clear, ..Default::default() };
    let mut app = Headless::new(&options, 2., build).expect("a device that draws");
    app.frame();
    app
}

/// Writes the page as it is now to `DIR/NAME.png`.
pub fn save(app: &mut Headless, dir: &Path, name: &str, size: (f64, f64), pointer: Option<Point>) {
    let file = dir.join(format!("{name}.png"));
    let mut child = ffmpeg(size, 1, &["-frames:v", "1", "-pix_fmt", "rgb24", "-pred", "mixed"], &file);
    give(&mut child, app, pointer);
    end(child, &file);
}

/// Writes `seconds` of the page to `DIR/films/NAME.webm`, 60 frames a second, and the frame at `still` seconds to
/// `DIR/img/NAME.png`. `direct` is called before each frame with the
/// seconds that have gone, and says where the pointer is, if the film shows it. With `ONLY` in the
/// environment it writes only the films with that in their names.
pub fn film(
    mut app: Headless,
    dir: &Path,
    name: &str,
    size: (f64, f64),
    (seconds, still): (f32, f32),
    mut direct: impl FnMut(&mut Ui, f32) -> Option<Point>,
) {
    if !wanted(name) {
        return;
    }
    let file = dir.join(format!("films/{name}.webm"));
    let mut child = ffmpeg(size, 60, &[&VP9[..], &COLORS].concat(), &file);
    for frame in 0..(seconds * 60.) as u32 {
        let pointer = direct(app.ui(), frame as f32 / 60.);
        app.frame();
        give(&mut child, &mut app, pointer);
        if frame == (still * 60.) as u32 {
            save(&mut app, &dir.join("img"), name, size, pointer);
        }
    }
    end(child, &file);
}

const VP9: [&str; 11] = ["-c:v", "libvpx-vp9", "-crf", "36", "-b:v", "0", "-row-mt", "1", "-pix_fmt", "yuv420p", "-an"];

/// How `ffmpeg` keeps the colours of a film, so that a browser shows those of the pixels.
pub const COLORS: [&str; 10] = [
    "-vf",
    "scale=out_color_matrix=bt709:out_range=tv",
    "-colorspace",
    "bt709",
    "-color_primaries",
    "bt709",
    "-color_trc",
    "iec61966-2-1",
    "-color_range",
    "tv",
];

/// `ffmpeg` that waits for the pixels of pages of `size` points.
pub fn ffmpeg(size: (f64, f64), rate: u32, how: &[&str], file: &Path) -> Child {
    let pixels = format!("{}x{}", (size.0 * 2.).round(), (size.1 * 2.).round());
    Command::new("ffmpeg")
        .args(["-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "bgra", "-s", &pixels])
        .args(["-r", &rate.to_string(), "-i", "-"])
        .args(how)
        .arg(file)
        .stdin(Stdio::piped())
        .spawn()
        .expect("ffmpeg is installed")
}

/// Gives the page as it is now to `ffmpeg`, with an arrow where the `pointer` is.
pub fn give(child: &mut Child, app: &mut Headless, pointer: Option<Point>) {
    let width = (app.ui().viewport().w * 2.).round() as usize;
    let mut pixels = app.pixels().expect("the pixels of the page");
    if let Some(tip) = pointer {
        arrow(&mut pixels, width, tip);
    }
    child.stdin.as_mut().expect("it reads").write_all(&pixels).expect("ffmpeg takes the frame");
}

/// Waits until the file is whole.
pub fn end(mut child: Child, file: &Path) {
    drop(child.stdin.take());
    assert!(child.wait().expect("ffmpeg ends").success(), "ffmpeg did not write {}", file.display());
}

/// Moves the pointer of the app to `pos`, and gives it back for the film.
pub fn go(ui: &mut Ui, pos: Point) -> Option<Point> {
    ui.dispatch(Event::MouseMove { pos });
    Some(pos)
}

/// Holds the button from the second `down` to the second `up`, when `now` comes to them.
pub fn press(ui: &mut Ui, pos: Point, now: f32, down: f32, up: f32) {
    let comes = |to: f32| (to..to + 1. / 60.).contains(&now);
    if comes(down) {
        ui.dispatch(Event::MouseDown { pos });
    }
    if comes(up) {
        ui.dispatch(Event::MouseUp { pos });
    }
}

/// Films a hand that uses the page, light or dark by the end of `name`. Each line of `act` is a step of it:
///
/// - `to LABEL` moves the pointer to the middle of what a screen reader calls LABEL, or begins with that word for word when
///   nothing has that name alone. `to LABEL @ 0.2 0.5` goes to a place in it, as parts of its width and height, and
///   `to 120 40` to a point of the page. `to` alone leaves the page.
/// - `click` with the same words also presses there. `down` and `up` are the halves of a press, for a drag.
/// - `type WORDS`, `key KEYS` and `wheel DOWN SECONDS` are the keyboard and the wheel.
/// - `carry NAMES` has the hand carry files with these names from another app, and `drop` lets go of them.
/// - `set NUMBER` gives the number to `set`, for what the app itself changes, and `pour SECONDS` gives it all from 0 to 1.
/// - `wait SECONDS` lets it be seen.
/// - `still` writes the page as it is then to `DIR/img/NAME.png`, for a film whose first frame says little.
pub fn play(app: Headless, dir: &Path, name: &str, size: (f64, f64), act: &[&str], mut set: impl FnMut(&mut Ui, f32)) {
    let outside = point(size.0 as f32 * 0.72, size.1 as f32 + 24.);
    let (mut at, mut from) = (outside, outside);
    let mut steps = act.iter();
    let mut step: Option<(&str, &str)> = None;
    let mut gone = 0;
    let mut goal = outside;
    let mut files: Vec<PathBuf> = Vec::new();
    let mut sheet = None;
    let still = Cell::new(false);
    record(app, dir, name, size, &still, |ui, _| {
        loop {
            let (word, rest) = match step {
                Some(step) => step,
                None => {
                    let line = steps.next()?;
                    let next = line.split_once(' ').unwrap_or((line, ""));
                    (step, gone, from) = (Some(next), 0, at);
                    if matches!(next.0, "to" | "click") {
                        goal = if next.1.is_empty() { outside } else { place(ui, next.1) };
                    }
                    next
                }
            };
            let number = |i: usize| rest.split(' ').nth(i).and_then(|n| n.parse::<f32>().ok()).expect("a number");
            let far = ((goal.x - from.x).hypot(goal.y - from.y) / 420.).clamp(0.28, 0.8);
            let frames = |seconds: f32| (seconds * 60.).round() as u32;
            // How many frames the step takes.
            let long = match word {
                "to" => frames(far),
                "click" => frames(far) + 14,
                "wait" | "pour" => frames(number(0)),
                "wheel" => frames(number(1)),
                "type" => rest.chars().count() as u32 * 6,
                _ => 0,
            };
            if matches!(word, "to" | "click") && gone < frames(far) {
                let t = (gone + 1) as f32 / frames(far) as f32;
                let t = t * t * (3. - 2. * t);
                at = point(from.x + (goal.x - from.x) * t, from.y + (goal.y - from.y) * t);
                if t == 1. && goal == outside {
                    ui.dispatch(Event::MouseExit);
                } else if let Some(sheet) = sheet {
                    ui.files_over(at, &files);
                    ui.set_paint(sheet, |p| p.transform.translate = at);
                } else {
                    ui.dispatch(Event::MouseMove { pos: at });
                }
            }
            match word {
                "carry" => {
                    files = rest.split(' ').map(PathBuf::from).collect();
                    sheet = Some(carried(ui, files.len(), at));
                }
                "drop" => {
                    sheet.take().into_iter().for_each(|sheet| ui.remove(sheet));
                    ui.files_drop(at, std::mem::take(&mut files));
                }
                "click" if gone == frames(far) + 3 => {
                    ui.dispatch(Event::MouseDown { pos: at });
                }
                "click" if gone == frames(far) + 10 => {
                    ui.dispatch(Event::MouseUp { pos: at });
                }
                "down" => {
                    ui.dispatch(Event::MouseDown { pos: at });
                }
                "up" => {
                    ui.dispatch(Event::MouseUp { pos: at });
                }
                "key" => {
                    let edit = match rest {
                        "cmd-a" => Some(EditCommand::SelectAll),
                        "cmd-end" => Some(EditCommand::Move(Motion::End, false)),
                        "end" => Some(EditCommand::Move(Motion::LineEnd, false)),
                        "backspace" => Some(EditCommand::Delete(Motion::Left)),
                        "enter" => Some(EditCommand::Enter),
                        _ => None,
                    };
                    // As in a window: a widget has the key first, then the text that is written.
                    if !ui.key(&rest.parse().expect("a key"))
                        && let Some(edit) = edit
                    {
                        ui.edit(edit);
                    }
                }
                "set" => set(ui, number(0)),
                "pour" => set(ui, (gone + 1) as f32 / long as f32),
                "still" => still.set(true),
                "wheel" => {
                    // As a finger does it: quick at first, and then it runs out.
                    let left = |frame: u32| (1. - frame as f32 / long as f32).powi(3);
                    let delta = point(0., number(0) * (left(gone) - left(gone + 1)));
                    ui.dispatch(Event::Scroll { pos: at, delta });
                }
                "type" if gone.is_multiple_of(6) => {
                    let letter = rest.chars().nth(gone as usize / 6).expect("a letter for each step");
                    ui.edit(EditCommand::Insert(letter.into()));
                }
                "to" | "click" | "type" | "wait" => {}
                _ => panic!("{name}: there is no step \"{word}\""),
            }
            gone += 1;
            if gone >= long {
                step = None;
            }
            if long > 0 {
                return Some(at);
            }
        }
    });
}

/// The files that the hand carries, as a system shows them: a few sheets at the pointer, with their number.
fn carried(ui: &mut Ui, count: usize, at: Point) -> NodeId {
    let sheet = |i: usize| {
        let by = i as f32 * 5.;
        let sheet = div().absolute().left(12. + by).top(8. + by).w(34.).h(42.).rounded(5.);
        sheet.bg(rgb(0xffffff)).border(1.).border_color(rgb(0xa9b4e4)).shadow(
            Color::BLACK.opacity(0.14),
            point(0., 3.),
            10.,
            -2.,
        )
    };
    let badge = div().absolute().left(46.).top(48.).size(20.).rounded_full().bg(rgb(0x2743d6)).items_center();
    let words = text(count.to_string()).text_size(12.).text_color(rgb(0xffffff)).font_weight(FONT_SEMIBOLD);
    let badge = badge.justify_center().child(words);
    let all = div().absolute().left(0.).top(0.).size(80.).ignore_pointer().children((0..count).map(sheet)).child(badge);
    let all = ui.append(ui.root(), all).expect("the page is there");
    ui.set_paint(all, |p| p.transform.translate = at);
    all
}

/// Where the words of a step say: see `play`.
fn place(ui: &Ui, words: &str) -> Point {
    let numbers = |words: &str| -> Option<Point> {
        let (x, y) = words.trim().split_once(' ')?;
        Some(point(x.parse().ok()?, y.parse().ok()?))
    };
    if let Some(at) = numbers(words) {
        return at;
    }
    let (label, part) = words.split_once(" @ ").unwrap_or((words, "0.5 0.5"));
    let part = numbers(part).expect("two parts after the @");
    let tree = ui.access_tree();
    // What is over the page comes last.
    let node =
        tree.iter().rev().find(|n| n.label == label).or_else(|| tree.iter().find(|n| n.label.starts_with(label)));
    let Some(node) = node else {
        let labels: Vec<_> = tree.iter().map(|n| (n.role, n.label.as_str(), n.bounds)).collect();
        panic!("nothing is called \"{label}\" in {labels:#?}");
    };
    let b = node.bounds;
    point(b.x + b.w * part.x, b.y + b.h * part.y)
}

/// Whether the film or picture of that name is wanted: with `ONLY` in the environment those with its words in their names
/// are, or those that begin with them when a `^` stands before them.
pub fn wanted(name: &str) -> bool {
    let Ok(only) = std::env::var("ONLY") else { return true };
    only.strip_prefix('^').map_or(name.contains(&only), |start| name.starts_with(start))
}

/// Writes a film for as long as `direct` says where the pointer is, and a picture of the frame at which it sets `still`.
fn record(
    mut app: Headless,
    dir: &Path,
    name: &str,
    size: (f64, f64),
    still: &Cell<bool>,
    mut direct: impl FnMut(&mut Ui, u32) -> Option<Point>,
) {
    if !wanted(name) {
        return;
    }
    std::fs::create_dir_all(dir.join("films")).expect("make the folder");
    let file = dir.join(format!("films/{name}.webm"));
    let mut child = ffmpeg(size, 60, &[&VP9[..], &COLORS].concat(), &file);
    for frame in 0.. {
        let Some(pointer) = direct(app.ui(), frame) else { break };
        app.frame();
        give(&mut child, &mut app, Some(pointer));
        if still.take() {
            save(&mut app, &dir.join("img"), name, size, Some(pointer));
        }
    }
    end(child, &file);
}

/// Draws the arrow of a pointer whose tip is at `tip` over a picture that is `width` pixels wide, in the pixels of `Headless`.
/// The page has no node for it, as that would be under the pointer in place of the page.
fn arrow(pixels: &mut [u8], width: usize, tip: Point) {
    const EDGE: [(f32, f32); 7] =
        [(-1.2, -2.6), (-1.2, 17.2), (3.3, 13.4), (6.2, 20.2), (10.4, 18.4), (7.5, 11.8), (13.4, 11.4)];
    const FILL: [(f32, f32); 7] =
        [(0., 0.), (0., 14.6), (3.8, 11.4), (6.9, 18.6), (8.9, 17.7), (5.8, 10.6), (10.6, 10.3)];
    let height = pixels.len() / 4 / width;
    let inside = |shape: &[(f32, f32)], x: f32, y: f32| {
        let edges = shape.iter().zip(shape.iter().cycle().skip(1));
        edges.filter(|((ax, ay), (bx, by))| (ay > &y) != (by > &y) && x < ax + (y - ay) / (by - ay) * (bx - ax)).count()
            % 2
            == 1
    };
    let (left, top) = ((tip.x * 2.) as isize - 4, (tip.y * 2.) as isize - 6);
    for (dx, dy) in (0..34 * 52).map(|i| (i % 34, i / 34)) {
        let (px, py) = (left + dx, top + dy);
        if px < 0 || py < 0 || px as usize >= width || py as usize >= height {
            continue;
        }
        let pixel = &mut pixels[(py as usize * width + px as usize) * 4..][..3];
        for (shape, color) in [(&EDGE, 255.), (&FILL, 16.)] {
            let hits = (0..16).filter(|i| {
                let (sx, sy) = ((i % 4) as f32 / 4. + 0.125, (i / 4) as f32 / 4. + 0.125);
                inside(shape, (px as f32 + sx) / 2. - tip.x, (py as f32 + sy) / 2. - tip.y)
            });
            let share = hits.count() as f32 / 16.;
            pixel.iter_mut().for_each(|c| *c = (*c as f32 + (color - *c as f32) * share).round() as u8);
        }
    }
}
