//! What the programs that draw the newer pictures and the films of the site share. They run on macOS and on Linux, and
//! hand their pixels to `ffmpeg`, which has to be installed. The pictures on the site come from macOS, for its font.

use std::io::Write;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use organza::{App, Color, El, Event, Point, Ui, div, rgb};
use organza_desktop::{Headless, WindowOptions};
use organza_widgets::Theme;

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
    if std::env::var("ONLY").is_ok_and(|only| !name.contains(&only)) {
        return;
    }
    let file = dir.join(format!("films/{name}.webm"));
    let vp9 = ["-c:v", "libvpx-vp9", "-crf", "36", "-b:v", "0", "-row-mt", "1", "-pix_fmt", "yuv420p", "-an"];
    // The colours have to be those of the page around the film.
    let vp9 = [&vp9[..], &COLORS].concat();
    let mut child = ffmpeg(size, 60, &vp9, &file);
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
