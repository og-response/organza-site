//! The widgets for an assistant, for an Organza that has them:
//! `cargo run --release --manifest-path pictures/Cargo.toml --features assistant --bin assistant -- DIR`. It writes a film of
//! each to `DIR/films` and one frame of it to `DIR/img`, light and dark. What the hand does is in `acts.rs`.

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("usage: assistant DIR"));
    for part in ["films", "img"] {
        std::fs::create_dir_all(dir.join(part)).expect("make the folder");
    }
    films::write_all(&dir);
}

mod films {
    use std::path::Path;

    use organza::{El, Icon, IconId, ImageId, Ui, div, icons};
    use organza_site_pictures::{act, cloth, open, play, tones, wanted};
    use organza_widgets::{Attachment, PromptBox, Theme, ThinkingSteps, Value, Voice};

    // sample: voice-bead
    fn ball(theme: &Theme, voice: &Value<Voice>, level: &Value<f32>) -> El {
        // Set `voice` when the assistant begins to listen, to think or to speak, and `level` to how loud it is there.
        theme.voice_bead(["Ready", "Listening", "Thinking", "Speaking"], voice, level).size(300.)
    }
    // end

    // sample: prompt-box
    fn ask(theme: &Theme, plus: IconId, pattern: ImageId) -> PromptBox {
        let tools = theme.clone();
        theme
            .prompt_box("Ask the loom", |ui, ask, prompt| {
                println!("{} and {} files", prompt.words, prompt.attachments.len());
                ask.set_busy(ui, true);
            })
            .on_stop(|ui, ask| ask.set_busy(ui, false))
            .tools(move |ask| {
                let ask = ask.clone();
                tools.icon_button(plus, "Attach a pattern").on_click(move |ui, _| {
                    ask.attach(ui, Attachment::new(1, "harbour.png").note("84 KB").picture(pattern));
                })
            })
    }
    // end

    // sample: thinking-steps
    fn next(ui: &mut Ui, steps: &ThinkingSteps, at: usize) {
        match at {
            1 => steps.push(ui, "Counting the threads"),
            2 => steps.push(ui, "Comparing two dyes"),
            3 => steps.note(ui, "The blue one fades less in the sun."),
            4 => steps.push(ui, "Choosing a loom"),
            _ => steps.finish(ui, "Thought about your cloth"),
        }
    }
    // end

    /// How loud a voice is, `share` of the way through what it says: words with a breath between them.
    fn loud(share: f32) -> f32 {
        let t = share * 2.4;
        let words = (t * 7.3).sin() * 0.5 + (t * 12.1 + 1.).sin() * 0.3 + (t * 3.1).sin() * 0.35;
        (0.45 + words * 0.6).clamp(0.04, 1.) * (share * 8.).min((1. - share) * 8.).min(1.)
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
            let middle = |el: El| div().size_full().flex_col().items_center().justify_center().child(el);
            write("voice-bead", (400., 320.), &|_| {
                let (voice, level) = (Value::new(Voice::Idle), Value::new(0.));
                let page = middle(ball(t, &voice, &level));
                // Numbers from 10 on are what it does, and those up to 1 how far it is in what it says.
                let set = move |ui: &mut Ui, to: f32| {
                    let states = [Voice::Idle, Voice::Listening, Voice::Thinking, Voice::Speaking];
                    match (to as usize).checked_sub(10) {
                        Some(state) => voice.set(ui, states[state]),
                        None => level.set(ui, loud(to)),
                    }
                };
                (page, Box::new(set))
            });
            write("prompt-box", (520., 260.), &|ui| {
                let plus = ui.add_icon(Icon::from_svg(icons::PLUS).expect("a valid icon"));
                let pattern = ui.add_image(cloth(0x0f3d5c, 0x8fe3e0, 6.6));
                let ask = ask(t, plus, pattern);
                let page = div().size_full().flex_col().justify_end().px(40.).pb(48.).child(ask.el());
                (page, Box::new(|_, _| {}))
            });
            write("thinking-steps", (460., 250.), &|_| {
                let steps = t.thinking_steps("Thinking");
                let page = div().size_full().flex_col().px(50.).pt(34.).child(steps.el());
                (page, Box::new(move |ui, to| next(ui, &steps, to as usize)))
            });
        }
    }
}
