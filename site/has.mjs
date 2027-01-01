// What the Organza in the folder organza/ has. A page about something that is not merged yet waits for it: it says
// `needs: NAME` at its top, or has the words between `{{with NAME}}` and `{{end}}`. The site is built again after each
// change of Organza, so such a page goes online by itself, and nothing here is shown before it is there.
//
// `node site/has.mjs` prints the features of pictures/Cargo.toml that this Organza can build.
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

/** Every public name of Organza, as `- \`.name(…)\`` or `- \`Type::name(…)\``, under the name of its crate. */
const names = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "../organza/skills/organza/references/api.md"), "utf8");

/** Whether there is a method, a function or a crate of that name. Several names, with spaces between them, all have to be there. */
export const has = (wanted) => wanted.trim().split(/\s+/).every((name) => new RegExp(`^(?:- \`(?:\\.|\\w+::)?|## )${name}\\b`, "m").test(names));

/** `text` without the parts for another Organza than this one. */
export const forThisOne = (text) =>
  text.replace(/^\{\{(with|without) ([^}]+)\}\}\n([\s\S]*?)^\{\{end\}\}\n?/gm, (_, word, wanted, part) => (has(wanted) === (word === "with") ? part : ""));

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const features = { menus: "checked_when on_select_rows", depth: "card_ring", letters: "reveal_text backdrop_blur", cards: "soft_card route_map", motion: "launch_bar endless_row confetti", assistant: "voice_bead prompt_box thinking_steps", album: "notice_pile picture_grid open_tour", data: "globe flow_ribbons activity_grid", boards: "node_graph day_plan", everyday: "sortable range_slider file_drop", header: "window_bar tab_strip tool_row search_field", rolyn: "pace_bar pace_ring forecast_line gloss_tile ambient_light floating_bar on_page" };
  console.log(Object.keys(features).filter((feature) => has(features[feature])).join(","));
}
