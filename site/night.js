/* The view from Kidoku's window, as large as the page: the app's own town (sky.png), a moon that fills as lines are read, and comments
   that cross the sky. It is drawn on a small canvas and enlarged, so every pixel stays one square. */
(() => {
  const LIT = "#ffe29b", DARK = "#2a1b6e", INK = "#0c0830", CALM = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const WORDS = [["がんばれ〜", "#ffb2d5"], ["GJ!!  (^_^)b", LIT], ["8888888", "#9be3b2"], ["神翻訳", "#ff98c6"], ["乙です (・ω・)ﾉ", "#f3ecff"], ["wktk (・∀・)", "#aec9ff"], ["きたーーー！", "#f3ecff"], ["keep going~", "#ffb2d5"], ["wwwww", "#9be3b2"], ["nice TL (^o^)/", LIT]];
  const PARTY = [["8888888", "#9be3b2"], ["GJ!!!", LIT], ["おつかれ〜", "#ffb2d5"], ["8888888888", "#9be3b2"], ["神翻訳", "#ff98c6"], ["完走おめ！", LIT], ["GJ  (^_^)b", "#f3ecff"], ["乙です (・ω・)ﾉ", "#ffb2d5"]];

  window.Night = function (canvas, options = {}) {
    const o = { town: 0.27, moon: { x: 0.78, y: 0.33, r: 0.17 }, phase: 0, ...options }, g = canvas.getContext("2d"), strip = new Image();
    let W = 0, H = 0, scale = 4, stars = [], beat = 0, tick = 0, party = 0, rain = false, wet = 0, drops = [], falling = [], sparks = [], blades = 0, dark = false;
    let roofs = [], panes = []; const out = new Set();
    strip.src = "media/sky.png";

    function size() {
      const w = canvas.clientWidth, h = canvas.clientHeight; if (!w || !h) return;
      scale = Math.max(2, Math.round(h * o.town / 40)); W = canvas.width = Math.ceil(w / scale); H = canvas.height = Math.ceil(h / scale);
      canvas.style.width = W * scale + "px"; canvas.style.height = H * scale + "px";
      let seed = 7; const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
      stars = Array.from({ length: Math.round(W * H / 240) }, () => [Math.floor(rnd() * W), Math.floor(rnd() * (H - 34)), rnd(), Math.floor(rnd() * 40)]);
      drops = Array.from({ length: Math.round(W * H / 300) }, () => [rnd() * W, rnd() * H, 5 + rnd() * 3]);
      draw();
    }
    /* Where the roofs and the lit windows are, read from the town itself */
    function survey() {
      try {
        const c = document.createElement("canvas"); c.width = 400; c.height = 40; const k = c.getContext("2d"); k.drawImage(strip, 0, 0); const d = k.getImageData(0, 0, 400, 40).data, at = (x, y) => { const i = (y * 400 + x) * 4; return d[i + 3] < 200 ? "" : d[i] === 12 && d[i + 1] === 8 ? "wall" : d[i] === 255 && d[i + 1] === 226 ? "pane" : ""; };
        roofs = Array.from({ length: 400 }, (_, x) => { let y = 39; while (y > 0 && at(x, y)) y--; return y < 38 ? y : -1; });
        for (let y = 8; y < 39; y++) for (let x = 0; x < 399; x++) if (at(x, y) === "pane" && at(x - 1, y) !== "pane" && at(x, y - 1) !== "pane") panes.push([x, y]);
      } catch { /* the town stays as it is drawn */ }
    }
    const plus = (x, y, c) => { g.fillStyle = c; g.fillRect(x - 2, y, 5, 1); g.fillRect(x, y - 2, 1, 5); };
    function town() {
      if (strip.naturalWidth) for (let x = 0; x < W; x += 400) {
        g.drawImage(strip, x, H - 40); g.fillStyle = "#1d1650";
        panes.forEach(([a, b], i) => { if (dark || out.has(i)) g.fillRect(x + a, H - 40 + b, 2, 2); });
      }
      if (blades > 0) for (let x = 0; x < W; x++) { const y = roofs[x % 400]; if (y > 0) { const h = Math.min(blades, [1, 3, 2, 4, 1, 2, 3][x % 7]); g.fillStyle = x % 3 ? "#9be3b2" : "#5fae7c"; g.fillRect(x + ((beat >> 3) + x) % 2 * (h > 2 ? 1 : 0), H - 40 + y - h + 1, 1, h); } }
    }
    function draw() {
      g.fillStyle = "#161348"; g.fillRect(0, 0, W, H);
      const top = H - 40;                       // darker towards the top, one dithered row between two bands
      ["#0f0c33", "#120f3d", "#141142"].forEach((c, i) => { const y = Math.round(top * [0, 0.3, 0.6][i]), e = Math.round(top * [0.3, 0.6, 0.85][i]); g.fillStyle = c; g.fillRect(0, y, W, e - y); for (let x = 0; x < W; x += 2) { g.fillRect(x, e, 1, 1); g.fillRect(x + 1, e + 1, 1, 1); } });
      for (const [x, y, k, at] of stars) {
        if (wet > 0 && k < wet * 0.8) continue;  // clouds take the small ones first
        const twinkle = (tick + at) % 40;
        if (k > 0.93) plus(x, y, twinkle < 3 ? "#c3b5d6" : k > 0.97 ? LIT : "#f3ecff");
        else if (twinkle > 1) { g.fillStyle = k > 0.6 ? "#f3ecff" : "#a99bd0"; g.fillRect(x, y, 1, 1); }
      }
      if (o.moon.wide) town();                  // a moon that comes closer passes in front of the town
      const r = Math.round(o.moon.wide ? o.moon.r * H : Math.min(o.moon.r * H, W * 0.24)), cx = Math.round(o.moon.x * W), cy = Math.round(o.moon.y * H), q = 0.14 + 0.86 * Math.min(1, Math.max(0, o.phase));
      for (let y = Math.max(-r, -cy); y < Math.min(r, H - cy); y++) {
        const half = Math.round(Math.sqrt(r * r - (y + 0.5) ** 2)), from = Math.round(half * (1 - 2 * q));
        g.fillStyle = DARK; g.fillRect(cx - half, cy + y, half * 2, 1);
        if (half > from) { g.fillStyle = LIT; g.fillRect(cx + from, cy + y, half - from, 1); }
      }
      if (party > 0) [[-1.35, -0.7], [-1.2, 0.6], [1.25, -0.5], [1.3, 0.75], [0.1, -1.35], [-0.5, 1.3]].forEach(([x, y], i) => { if ((tick + i) % 3) plus(Math.round(cx + x * r), Math.round(cy + y * r), i % 2 ? "#ffb2d5" : LIT); });
      for (const f of falling) for (let i = 0; i < 9; i++) { g.fillStyle = i < 2 ? "#fff" : i < 5 ? LIT : "#a8437a"; g.fillRect(Math.round(f.x + i * f.d), Math.round(f.y - i * 0.6), i < 3 ? 2 : 1, 1); }
      if (!o.moon.wide) town();
      if (wet > 0) { g.fillStyle = "#8ea2e6"; const n = drops.length * wet; for (let i = 0; i < n; i++) { const d = drops[i]; g.fillRect(Math.round(d[0]), Math.round(d[1]), 1, i % 3 ? 3 : 5); } g.fillStyle = "#c9d4ff"; for (let i = 0; i < n / 6; i++) { const x = (i * 37 + beat * 11) % W, y = roofs[x % 400]; g.fillRect(x, H - 40 + (y > 0 ? y : 38), 1, 1); } }
      for (const s of sparks) { g.fillStyle = s.c; g.fillRect(Math.round(s.x), Math.round(s.y), 1, 1); }
    }
    function step() {
      if (document.hidden) return; beat++; const slow = beat % 3 === 0; if (slow) { tick++; if (party) party--; }
      const lively = rain || wet > 0 || falling.length || sparks.length;
      if (rain && wet < 1) wet = Math.min(1, wet + 0.03); else if (!rain && wet > 0) wet = Math.max(0, wet - 0.04);
      if (wet > 0) for (const d of drops) { d[1] += d[2]; d[0] -= 0.8; if (d[1] > H) { d[1] = -4; d[0] = Math.random() * (W + 20); } }
      falling = falling.filter((f) => { f.x -= f.d * 4; f.y += 2.4; return f.y < H - 24 && f.x > -12 && f.x < W + 12; });
      sparks = sparks.filter((s) => { s.x += s.u; s.y += s.v; s.v += 0.05; s.u *= 0.96; return --s.life > 0; });
      if (slow && panes.length && tick % 9 === 0) { const i = Math.floor(Math.random() * panes.length); if (out.has(i)) out.delete(i); else if (out.size < panes.length / 3) out.add(i); }
      if (blades > 0 && slow && blades < 4) blades++;
      if (slow || lively) draw();
    }
    strip.onload = () => { survey(); draw(); };
    let width = 0; const fit = () => { if (innerWidth !== width || innerWidth > 760) { width = innerWidth; canvas.style.width = canvas.style.height = ""; size(); } };
    addEventListener("resize", fit); fit();
    if (!CALM) setInterval(step, 66);
    return {
      set phase(v) { if (Math.abs(v - o.phase) > 0.002) { o.phase = v; draw(); } }, get phase() { return o.phase; },
      set moon(m) { o.moon = m; draw(); }, get moon() { return o.moon; },
      set rain(v) { rain = v && !CALM; }, get rain() { return rain; },
      set lights(v) { dark = !v; draw(); }, get lights() { return !dark; },
      set grass(v) { blades = v ? (CALM ? 4 : 1) : 0; draw(); }, get grass() { return blades > 0; },
      cheer() { party = 40; draw(); },
      /** a falling star: from a point in CSS pixels, or from anywhere high up */
      fall(x, y) { if (!CALM) falling.push({ x: x === undefined ? W * (0.35 + Math.random() * 0.6) : x / scale, y: y === undefined ? Math.random() * H * 0.25 : y / scale, d: 1 }); },
      /** a firework, in shares of the sky */
      burst(x, y, tint) { if (CALM) return; const n = 26, c = tint || ["#ff98c6", LIT, "#9be3b2", "#aec9ff"][Math.floor(Math.random() * 4)]; for (let i = 0; i < n; i++) { const a = i / n * Math.PI * 2, v = i % 2 ? 1.9 : 1.1; sparks.push({ x: x * W, y: y * H, u: Math.cos(a) * v, v: Math.sin(a) * v - 0.3, c, life: 16 + (i % 5) * 2 }); } },
      get px() { return scale; }, get ground() { return H * scale; },
    };
  };

  /** Comments crossing the sky, right to left. `say` sends one of the visitor's own. */
  window.Lanes = function (holder, { rows = 5, from = 0.1, to = 0.62, every = 1500 } = {}) {
    let next = 0, lane = 0;
    function fly(text, tint, own, node) {
      if (CALM && !own) return;
      const e = node || document.createElement("span"); if (!node) { e.textContent = text; e.style.color = tint; } if (own) { e.style.outline = "2px solid " + tint; e.style.outlineOffset = "0.3em"; }
      lane = (lane + 2) % rows; e.style.top = (from + (to - from) * lane / rows) * 100 + "%"; holder.append(e);
      if (CALM) { e.style.left = "8%"; setTimeout(() => e.remove(), 4000); return; }
      const way = innerWidth + e.offsetWidth + 60;
      e.animate([{ transform: "none" }, { transform: `translateX(${-way}px)` }], { duration: way / (own ? 0.17 : 0.13 + 0.03 * (lane % 2)), easing: `steps(${Math.round(way / 6)})` }).onfinish = () => e.remove();
    }
    const timer = CALM ? 0 : setInterval(() => { if (!document.hidden && holder.childElementCount < 14) { const w = WORDS[next++ % WORDS.length]; fly(w[0], w[1]); } }, every);
    return { say: (t) => fly(t, LIT, true), send: (node) => fly("", "", false, node), cheer() { if (!CALM) PARTY.concat(PARTY).forEach((w, i) => setTimeout(() => fly(w[0], w[1]), i * 170)); }, stop() { clearInterval(timer); } };
  };
})();
