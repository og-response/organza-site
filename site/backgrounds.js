// The toy "backgrounds that move": a large one, and a small picture of each to choose it by. A choice plays its film.
//
//   <div data-toy="backgrounds" data-from="../"> <span class="shot"><img></span> <fieldset> radio buttons </fieldset> </div>
//
// - Without the script the first one is there, as a picture.
// - film.js before this script, film.css.
(() => {
  for (const root of document.querySelectorAll('[data-toy="backgrounds"]')) {
    const { from } = root.dataset;
    const host = root.querySelector(".shot");
    const picture = host.querySelector("img");
    const chosen = () => root.querySelector("input:checked");
    const film = new Film(host, () => `${from}films/backgrounds/${chosen().value}.webm`);
    root.addEventListener("change", () => {
      const { value } = chosen();
      picture.src = `${from}img/backgrounds/${value}.jpg`;
      picture.alt = `The background ${chosen().closest("label").textContent.trim()}`;
      film.change();
      // The hand that chose it wants to see it move, but for one who asked for less motion.
      film.held = !matchMedia("(prefers-reduced-motion: reduce)").matches;
      film.turn();
    });
    // A browser may keep an earlier choice when the page is loaded again.
    if (!chosen().defaultChecked) root.querySelector("input[checked]").checked = true;
  }
})();
