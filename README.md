# The Organza site

The website of [Organza](https://github.com/og-response/organza), a native GPU UI framework for Rust: **https://organza.ostinos.com/**

The guide, the changelog, the comparisons and the numbers are read from Organza itself, so it has to lie in the folder `organza`:

```sh
git clone https://github.com/og-response/organza   # or a link to the one you have: ln -s ../organza organza
node site/build.mjs
```

This writes the site to `site/dist`. It needs Node and no packages. Open `site/dist/index.html` to look at it.

`.github/workflows/site.yml` puts the site online after each change here, and looks every hour whether Organza has changed. `pictures.yml` proves every day that the code on the pages still compiles with the newest Organza.

## What is where

- **News:** add `site/news/YYYY-MM-DD-name.md`. The first page shows the four newest, and the feed has them all. Each post gets a cloth of its own, woven from its name by `site/weave.mjs`.
- **The first page** is `site/home.md`: a heading, a few words, and `{{name}}` for the thing to touch. `site/build.mjs` has what each name stands for.
- **The cloth** of the first page and of the 404 page is `site/cloth.js`: one WebGL 2 canvas over whatever `[data-cloth]` holds. It draws no frame while it hangs still.
- **What reacts** is real frames of Organza, drawn ahead of time; the scripts only choose which one to show. `site/loom.js` opens another weave in the app on the first page (`site/loom`), `site/live.js` runs the widgets (`site/live`), `site/cells.js` changes one cell of a table (`site/cells`), and `site/race.js` draws the race from the numbers of the benchmarks. `site/build.mjs` adds a script only to the pages that need it.
- **Components:** add `site/components/NAME.md`, and in a program of `pictures/src/bin` a sample between `// sample: NAME` and `// end`. The code on the page is that sample. Then give it a place in `QUILTS` in `site/build.mjs`.
- **What is not merged yet** can be written ahead of time. A page or a news post with `needs: NAME` at its top, and the words between `{{with NAME}}` and `{{end}}`, wait until Organza's `skills/organza/references/api.md` has that name. They go online by themselves within an hour after the merge. `site/has.mjs` does this. A news post needs its date set to that day.
- **Pictures:** `sh site/pictures.sh` draws those of `site`, `kit`, `loom`, `live` and `cells` again with the programs in `pictures`, on a Mac with Rust and Chrome.
- **Pictures without a Mac:** a push to a branch that changes `pictures` runs `draw.yml`. It draws `kit`, `stills` (all that `pictures.sh` draws), `menus`, `depth`, `letters`, `cards`, `motion`, `assistant`, `album`, `data`, `boards`, `everyday`, `header` and `backgrounds`, each with the branch of Organza that has what it shows, and puts the files in the commit `refs/drawn/PROGRAM`. The first lines of `draw.yml` say how to fetch them.
- **Films** are drawn by the same programs, frame by frame at 60 a second, as WebM in `site/films`. A component with a film there plays it: `site/film.js` loads it when it comes into view, plays it once in the list and again and again on its own page, and has a button to stop it. With reduced motion it waits for a press. What the pointer and the keys do in a film of a widget is in `pictures/src/acts.rs`. `site/backgrounds.js` is the choice of the twelve backgrounds.
- **Guide, changelog, roadmap and comparisons** are read from the Markdown files of Organza. The numbers of the race with Blood come from the tables of `docs/COMPARISON-BLOOD.md`.
- **Results** is `site/results.md`. `site/results.mjs` reads its numbers from the tables of `BENCHMARKS.md` and `docs/COMPARISON-BLOOD.md`, and what is behind comes from `ROADMAP.md`, all in Organza: change them there. The test counts are in `site/results/tests.md`, and the pictures beside it come from the runs of `web.yml` and `phone.yml`. Each part has a script: `stitches.js`, `scenes.js`, `crossings.js` and `screens.js`, with `choice.js` for their rows of choices.
- **For AI agents:** `site/agents.md` is the page, `site/agents/prompt.md` the prompt that visitors copy, `site/agents/made-*.png` the app that an agent made from it, and `site/agents/tests.md` what our tests of the skill gave. The build copies `skills/organza` of Organza to `skill/`, writes each page a second time as Markdown at `PAGE.html.md`, and all of it to `llms.txt` and `llms-full.txt`.

The build stops at a link, a heading or a picture that does not exist. `node .claude/skills/organza-site/scripts/check.mjs` then opens every page in Chrome at eight widths in both tones and lists what looks wrong. The design rules are in `.claude/skills/organza-site/SKILL.md`.

Licensed under the Apache License 2.0, as Organza is.
