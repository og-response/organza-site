// Films of what moves in Organza. Each frame is one that Organza drew, and the page shows a picture of it until then.
//
//   <figure class="shot" data-film="films/card-ring" data-tones> two <img>, light and dark </figure>
//
// - `data-film` is the file without `-light.webm`, or without `.webm` when there is one film for both tones.
// - A mouse that rests on the picture plays it, for as long as it is there. A press, Enter or Space plays it until the
//   next one. Nothing plays by itself, nothing is loaded before that, and out of view a film stands still.
// - With reduced motion only a press plays it.
//
// backgrounds.js uses `Film` too, with another film for each choice.
(() => {
  const isDark = () => getComputedStyle(document.documentElement).colorScheme.includes("dark");
  const still = matchMedia("(prefers-reduced-motion: reduce)");

  window.Film = class {
    /** `host` holds the picture, and `file` gives the address of the film that belongs to it now. */
    constructor(host, file) {
      Object.assign(this, { host, file, held: false, pointed: false, shown: false });
      host.classList.add("film");
      this.video = Object.assign(document.createElement("video"), { muted: true, loop: true, playsInline: true, preload: "none" });
      this.video.setAttribute("aria-hidden", "true");
      this.button = Object.assign(document.createElement("button"), { type: "button" });
      this.button.innerHTML = '<svg viewBox="0 0 24 24" aria-hidden="true"><path class="film-play" d="M7 4.5v15l12.5-7.5z"/><path class="film-rest" d="M7 5v14M17 5v14"/></svg>';
      host.append(this.video, this.button);
      this.button.addEventListener("click", () => {
        this.held = !this.video.paused && this.held ? false : !this.held;
        if (!this.held) this.pointed = false;
        this.turn();
      });
      host.addEventListener("pointerenter", (event) => {
        if (event.pointerType !== "mouse" || still.matches) return;
        this.pointed = true;
        this.turn();
      });
      host.addEventListener("pointerleave", () => {
        this.pointed = false;
        this.turn();
      });
      // The picture stays below until there is a frame to show.
      this.video.addEventListener("playing", () => host.classList.add("film-runs"));
      new IntersectionObserver(([{ isIntersecting }]) => {
        this.shown = isIntersecting;
        if (!isIntersecting) this.held = false;
        this.turn();
      }).observe(host);
      document.addEventListener("tone", () => this.change());
      this.turn();
    }

    /** Plays or stands still, as the visitor wants it now. */
    turn() {
      const plays = this.shown && (this.held || this.pointed);
      this.host.classList.toggle("film-plays", plays);
      const picture = [...this.host.querySelectorAll("img")].find((image) => image.offsetParent) ?? this.host.querySelector("img");
      this.button.setAttribute("aria-label", `${plays && this.held ? "Stop" : "Play"} the film: ${picture.alt}`);
      if (!plays) return this.video.pause();
      if (!this.video.src) this.video.src = this.file();
      // A browser may refuse, or a pause may come before the first frame.
      this.video.play().catch(() => {});
    }

    /** Goes over to the film that `file` gives now. */
    change() {
      if (!this.video.src || this.video.src.endsWith(this.file())) return;
      this.host.classList.remove("film-runs");
      this.video.pause();
      this.video.removeAttribute("src");
      this.video.load();
      this.turn();
    }
  };

  for (const host of document.querySelectorAll("[data-film]")) {
    const { film, tones } = host.dataset;
    new Film(host, () => `${film}${tones === undefined ? "" : isDark() ? "-dark" : "-light"}.webm`);
  }
})();
