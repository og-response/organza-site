//! The films of the moving backgrounds, and a small picture of each:
//! `cargo run --release --manifest-path pictures/backgrounds/Cargo.toml -- DIR`. It writes `DIR/films/backgrounds/NAME.webm`,
//! and `NAME.jpg` and `NAME-small.jpg` beside it in `DIR/img/backgrounds`.

use std::path::Path;

use organza::{El, div, rgb};
use organza_shaders::all;
use organza_site_pictures::{COLORS, end, ffmpeg, give, open};

// The code on the page.
#[allow(dead_code)]
mod shown {
    use organza::{El, div, rgb, text};
    use organza_shaders::{borealis, bloom};

    // sample: moving-backgrounds
    fn welcome(words: &str) -> El {
        let words = text(words).text_size(40.).text_color(rgb(0xffffff));
        div().size_full().p(40.).bg_shader(borealis().speed(0.6)).child(words)
    }

    fn cover() -> El {
        let warm = [rgb(0xff6a3d), rgb(0xffc371), rgb(0xe0457b), rgb(0x4a2be0)];
        div().w(320.).h(180.).rounded(16.).bg_shader(bloom().colors(warm).grain(0.3).max_fps(30.))
    }
    // end
}

const SIZE: (f64, f64) = (640., 360.);
/// How long a film is, and the second at its end in which it goes over into its beginning.
const SECONDS: f32 = 8.;
const RATE: f32 = 30.;

fn page(fill: organza::ShaderFill) -> El {
    div().size_full().bg_shader(fill.follow_pointer(false))
}

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("usage: backgrounds DIR"));
    for part in ["films/backgrounds", "img/backgrounds"] {
        std::fs::create_dir_all(dir.join(part)).expect("make the folder");
    }
    let only = std::env::var("ONLY").unwrap_or_default();
    for (name, fill) in all().into_iter().filter(|(name, _)| name.contains(&only)) {
        write(&dir, name, fill);
    }
}

fn write(dir: &Path, name: &str, fill: organza::ShaderFill) {
    let mut app = open(SIZE, rgb(0x0c1338), |ui| {
        ui.append(ui.root(), page(fill.start(fill.start + 4.)));
        Box::new(())
    });
    // The last second fades into the first one, which is cut off, so that the film goes round without a jump.
    let whole = SECONDS - 1.;
    let round = format!(
        "[0]scale=1280:720:out_color_matrix=bt709:out_range=tv,split[a][b];[a]trim=0:1,setpts=PTS-STARTPTS[head];[b]trim=1:{SECONDS},setpts=PTS-STARTPTS[rest];\
         [rest][head]xfade=transition=fade:duration=1:offset={}",
        whole - 1.
    );
    let film = dir.join(format!("films/backgrounds/{name}.webm"));
    let how = ["-filter_complex", &round, "-c:v", "libvpx-vp9", "-crf", "40", "-b:v", "0", "-row-mt", "1"];
    let how = [&how[..], &COLORS[2..], &["-pix_fmt", "yuv420p", "-an"]].concat();
    let mut child = ffmpeg(SIZE, RATE as u32, &how, &film);
    for frame in 0..(SECONDS * RATE) as u32 {
        // The app runs at 60 frames a second, and every other one is in the film.
        (0..(60. / RATE) as u32).for_each(|_| app.frame());
        give(&mut child, &mut app, None);
        if frame == RATE as u32 {
            for (end_of_name, width) in [("", 1280), ("-small", 240)] {
                let file = dir.join(format!("img/backgrounds/{name}{end_of_name}.jpg"));
                let size = format!("scale={width}:-2:flags=area");
                let mut child = ffmpeg(SIZE, 1, &["-frames:v", "1", "-vf", &size, "-q:v", "4"], &file);
                give(&mut child, &mut app, None);
                end(child, &file);
            }
        }
    }
    end(child, &film);
}
