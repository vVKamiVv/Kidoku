/* Kidoku's website. The page is written in English; this script puts it into Japanese, and Translate turns it back, line by line. */
const $ = (i) => document.getElementById(i), root = document.documentElement, CALM = !root.classList.contains("motion");
const el = (t, c, x) => { const e = document.createElement(t); if (c) e.className = c; if (x) e.textContent = x; return e; };
const store = { get: () => { try { return localStorage.getItem("kidoku-read"); } catch { return null; } }, set: (v) => { try { v ? localStorage.setItem("kidoku-read", "1") : localStorage.removeItem("kidoku-read"); } catch { /* private window */ } } };
const wide = matchMedia("(min-width: 1100px)"), clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v)), soft = (t) => t * t * (3 - 2 * t), mix = (a, b, t) => a + (b - a) * t;
if (!CALM) root.classList.add("zoom");
const night = Night($("night"), { moon: { x: 0.77, y: 0.34, r: 0.2 } }), lanes = Lanes($("lanes"), { rows: 5, from: 0.12, to: 0.62 });
let mark = null, on = false, reading = false, finished = false, again = false, cur = null;

/* ---------- the cat, on the first low roof of the town ---------- */
const cat = $("cat"), says = $("says"), POSE = { idle: 0, done: 1, stopped: 2, alarmed: 3 };
let mood = "idle", beat = 0, hush;
function seat() { const k = night.px; $("watch").style.cssText = `left:${15 * k}px;top:${night.ground - 34 * k}px`; cat.style.setProperty("--k", k + "px"); }
function feel(m, words) { mood = m; clearTimeout(hush); says.textContent = words ?? { idle: "quiet night…", stopped: "stopped. Translate picks it up again", done: "all done, GJ!  8888888" }[m] ?? ""; cat.style.setProperty("--pose", POSE[m] ?? 4); }
function speak(words, ms = 3200) { says.textContent = words; clearTimeout(hush); hush = setTimeout(() => { says.textContent = ""; }, ms); }
seat(); addEventListener("resize", seat);
if (!CALM) setInterval(() => { beat++; if (mood === "run") cat.style.setProperty("--pose", beat % 12 < 2 ? 5 : 4); }, 200);
const PURR = ["…?", "nya.", "still on the job.", "(=^ω^=)", "it's a good roof.", "wwww", "ok, ok. nya!!"]; let pets = 0;
cat.onclick = () => { const w = PURR[pets++ % PURR.length]; speak(w); cat.style.setProperty("--pose", pets % 7 === 0 ? 3 : pets % 7 === 4 ? 1 : 4); setTimeout(() => cat.style.setProperty("--pose", POSE[mood] ?? 4), 1400); if (pets % 7 === 0) { night.cheer(); lanes.cheer(); } };
$("night").onclick = (e) => night.fall(e.clientX, e.clientY);

/* ---------- the lines of the page ---------- */
const EN = { first: "This page was in Japanese." }, hooks = {};
const parts = [...document.querySelectorAll("[data-ja]")].map((e) => ({ e, en: e.innerHTML, ja: e.dataset.ja, on: false, seen: false }));
const MENU = [["はじめから", "New Game"], ["つづきから", "Continue"], ["環境設定", "Settings"], ["ゲーム終了", "Quit"]];
[...$("menu").children].forEach((b, i) => { const p = { e: b.firstElementChild, en: MENU[i][1], ja: MENU[i][0], on: false, seen: false, paint: true, note: b.children[1] }; const at = parts.findIndex((q) => $("p5").contains(q.e)) + 1; parts.splice(at + i, 0, p); b.onclick = () => { put(p, !p.on); buttons(); }; });
const TOTAL = parts.length, of = new Map(parts.map((p) => [p.e, p]));
function show(p, english) {
  p.e.lang = english ? "en" : "ja"; p.e.translate = english; if (english) p.e.innerHTML = p.en; else p.e.textContent = p.ja;
  if (p.note) { p.note.replaceChildren(); if (english) p.note.append(el("s", "", "Game Over"), " Quit ✓"); }
}
function put(p, english, quick) {
  if (p.on === english) return; p.on = english; const e = p.e, hook = hooks[e.id]; e.getAnimations().forEach((a) => a.cancel()); e.classList.remove("turning");
  const end = () => { if (hook) hook(p.on); };
  if (quick || CALM || !near.has(p)) { show(p, english); end(); }
  else if (p.paint) e.animate([{ clipPath: "inset(0 0 0 0)" }, { clipPath: "inset(0 0 0 100%)" }], { duration: 220, easing: "steps(8)" }).onfinish = () => { show(p, p.on); e.animate([{ clipPath: "inset(0 100% 0 0)" }, { clipPath: "inset(0 0 0 0)" }], { duration: 300, easing: "steps(10)" }); end(); };
  else {
    e.classList.add("turning");
    e.animate([{ backgroundSize: "0% 100%", backgroundPosition: "0 0" }, { backgroundSize: "100% 100%", backgroundPosition: "0 0" }], { duration: 130, easing: "steps(6)", fill: "forwards" }).onfinish = (x) => {
      show(p, p.on); end(); x.target.cancel();
      e.animate([{ backgroundSize: "100% 100%", backgroundPosition: "100% 0" }, { backgroundSize: "0% 100%", backgroundPosition: "100% 0" }], { duration: 170, easing: "steps(8)" }).onfinish = () => e.classList.remove("turning");
    };
  }
  tell();
}
function tell() {
  finale();
  const n = parts.filter((p) => p.on && p.seen).length, p = n / TOTAL; night.phase = p; $("meter").style.setProperty("--p", p); $("meter").setAttribute("aria-valuenow", Math.round(p * 100)); $("count").textContent = `${n} / ${TOTAL} lines`;
  const whole = on && n === TOTAL; if (whole && !finished && !again) { finished = true; reading = false; night.cheer(); buttons(); } else if (!whole && finished) { finished = false; buttons(); }
}

/* A line turns once it's on the screen, one after another, faster when many wait. What has been scrolled past is done at once */
const near = new Set(); let busy = false;
const eye = new IntersectionObserver((l) => { let fresh = false; for (const x of l) { const p = of.get(x.target); if (x.isIntersecting) { near.add(p); fresh ||= !p.seen; p.seen = true; } else near.delete(p); } if (on) { if (fresh) tell(); work(); } }, { rootMargin: "0px 0px 6% 0px" });
function work() {
  if (busy || !on || swept) return; const wait = parts.filter((p) => near.has(p) && !p.on); if (!wait.length) return;
  busy = true; put(wait[0], true); setTimeout(() => { busy = false; work(); }, CALM ? 0 : clamp(1500 / wait.length, 45, 210));
}
function passed() { let n = 0; for (const p of parts) if (!p.seen && p.e.getBoundingClientRect().bottom < 0) { p.seen = true; n++; } for (const p of parts) if (on && p.seen && !p.on && !near.has(p) && p.e.getBoundingClientRect().bottom < 0) put(p, true, true); if (n || on) tell(); }

/* The big one: a front of letters crosses the whole screen, and every line it passes changes language */
let swept = false, wave = 0; const calmDown = () => { wave++; swept = false; $("sweep").classList.remove("on"); };
function sweep(english, done) {
  calmDown(); const here = (e) => { const r = e.getBoundingClientRect(); return r.bottom > 0 && r.top < innerHeight; }, me = wave, list = parts.filter((p) => p.on !== english && here(p.e)), c = $("sweep"), g = c.getContext("2d");
  if (CALM || document.hidden) { list.forEach((p) => put(p, english, true)); if (on) work(); return done && done(); }
  const S = innerWidth > 1900 ? 40 : innerWidth < 700 ? 24 : 32, W = Math.ceil(innerWidth / S), H = Math.ceil(innerHeight / S), band = Math.max(7, W * 0.3), JA = "あいうえおかきくけこさしすせそ日月夜猫読駅傘雨空町", ABC = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ!?", INKS = ["#ff98c6", "#ff98c6", "#aec9ff", "#ffe29b", "#251c38", "#322547"];
  const due = list.map((p) => { const r = p.e.getBoundingClientRect(); return { p, x: clamp((r.left + r.right) / 2 / S, 0, W) }; }), t0 = performance.now(), long = 1050; let last = -1;
  swept = true; c.width = W * S; c.height = H * S; c.classList.add("on"); g.textAlign = "center"; g.textBaseline = "middle"; g.font = `${Math.round(S * 0.8)}px DotGothic16, monospace`;
  requestAnimationFrame(function frame(t) {
    if (me !== wave) return;
    const k = (t - t0) / long, f = Math.floor((t - t0) / 45); if (f !== last) {
      last = f; g.clearRect(0, 0, c.width, c.height); const head = mix(-band / 2, W + band / 2, k);
      for (let x = Math.max(0, Math.floor(head - band / 2)); x < Math.min(W, head + band / 2); x++) { const far = Math.abs(x - head) / (band / 2), col = english ? x : W - 1 - x; for (let y = 0; y < H; y++) if (Math.random() > far * 1.15 - 0.1) { const ink = INKS[Math.floor(Math.random() * INKS.length)], set = (x > head) === english ? JA : ABC; g.fillStyle = ink; g.fillRect(col * S, y * S, S, S); if (Math.random() < 0.6) { g.fillStyle = ink[1] === "2" || ink[1] === "3" ? "#f3ecff" : "#151020"; g.fillText(set[Math.floor(Math.random() * set.length)], (col + 0.5) * S, (y + 0.55) * S); } } }
      for (const d of due) if (!d.ok && head >= (english ? d.x : W - d.x)) { d.ok = true; put(d.p, english, true); }
    }
    if (k < 1) requestAnimationFrame(frame); else { c.classList.remove("on"); swept = false; for (const d of due) put(d.p, english, true); if (done) done(); if (on) work(); }
  });
}

/* ---------- Translate, Stop, Remove translation ---------- */
function buttons() {
  $("run").disabled = reading; $("run").textContent = finished ? "▶ Read again" : on && !reading ? "▶ Read on" : "▶ Translate"; $("stop").disabled = !on || finished; $("stop").classList.toggle("stop", on && !finished); $("undo").disabled = !parts.some((p) => p.on);
  root.classList.toggle("on", on); $("again").parentElement && ($("again").hidden = !on);
}
function translate(auto = true) { reading = auto && !CALM; if (!on) { on = true; store.set(true); feel("run"); log(); engineFacts(); card(); memory(); verdict(); sweep(true, () => { buttons(); passed(); read(); }); } else if (CALM) { const [, next] = place(); if (next) scrollTo(0, next.y); } else read(); buttons(); }
function remove() { on = reading = again = finished = false; clearTimeout(timer); glide(); store.set(false); said = null; verdict(); [...$("twins").children].forEach((x) => { x.className = ""; }); parts.forEach((p) => { p.seen = near.has(p); if (!p.seen) put(p, false, true); }); sweep(false, () => { parts.forEach((p) => put(p, false, true)); buttons(); }); feel("idle"); log(); engineFacts(); card(); memory(); finale(); buttons(); }
function halt() { reading = false; if (again) { again = false; finished = on && parts.every((p) => p.on && p.seen); } clearTimeout(timer); glide(); buttons(); }
$("run").onclick = () => { if (finished) { clearTimeout(timer); glide(); scrollTo(0, 0); if (CALM) return; again = reading = true; finished = false; feel("run"); read(); buttons(); return; } translate(); };
$("stop").onclick = () => { const done = again; halt(); if (done) return; on = false; calmDown(); feel("stopped"); buttons(); };
$("undo").onclick = remove; $("again").onclick = () => { remove(); setTimeout(() => scrollTo(0, 0), CALM ? 0 : 700); }; $("start").onclick = () => translate(); document.querySelectorAll('a[href^="#"]').forEach((a) => a.addEventListener("click", () => { halt(); if (a.hash === "#get") setTimeout(() => { if (!on) translate(false); }, 120); })); /* once it has jumped there */
$("skip").onclick = () => { halt(); calmDown(); on = true; store.set(true); parts.forEach((p) => put(p, true, true)); feel("run"); log(); engineFacts(); card(); memory(); verdict(); buttons(); };

/* Left alone, it reads itself out: a rest as long as the text needs, then on to the next post. The wheel, a finger or a key takes over */
let timer, flight = 0, gliding = false, told = 0;
const stops = () => [...document.querySelectorAll(".open, .window, .post, .finale")].map((e) => { const y = e.offsetTop, h = e.offsetHeight, v = innerHeight - $("run").closest(".bar").offsetHeight; return { e, y: e.matches(".window") ? y + h - v - 2 : e.matches(".finale") ? y + (h - v) * 0.6 : Math.min(y + Math.max(0, h - v) * 0, document.body.scrollHeight) }; });
function glide(to, ms, then) { const me = ++flight; gliding = to !== undefined; if (!gliding) return; const from = scrollY, t0 = performance.now(); (function f(t) { if (me !== flight) return; const k = clamp((t - t0) / ms); scrollTo({ top: mix(from, to, soft(k)), behavior: "instant" }); if (k < 1) return requestAnimationFrame(f); gliding = false; if (then) then(); })(t0); }
const place = () => { const all = stops(), here = all.filter((s) => s.y <= scrollY + 60).pop() || all[0]; return [here, all[all.indexOf(here) + 1]]; };
function read() {
  if (!reading) return; clearTimeout(timer); const [here, next] = place(), words = here.e.textContent.trim().split(/\s+/).length;
  if (!next) return halt(); if (told++ < 2) speak("reading it out. Scroll to take over", 5000);
  timer = setTimeout(() => { if (!reading) return; const d = next.y - scrollY; glide(next.y, clamp(Math.abs(d) / innerHeight * 1000, 700, 4200), read); }, clamp(1300 + words * 130, 3200, 12000));
}
for (const e of ["wheel", "touchmove", "keydown"]) addEventListener(e, (x) => { if ((reading || gliding) && !(e === "keydown" && ["Shift", "Control", "Alt", "Meta", "Enter"].includes(x.key))) { halt(); says.textContent = ""; } }, { passive: true });

/* ---------- where the moon is, what the weather does ---------- */
const at = (e) => { const r = e.getBoundingClientRect(); return { top: r.top, run: clamp(-r.top / Math.max(1, r.height - innerHeight + 80)), hit: clamp(1 - Math.abs(r.top + r.height / 2 - innerHeight / 2) / (innerHeight * 0.8)) }; };
const SIDE = { x: 0.125, y: 0.34, r: 0.155 }, HERO = { x: 0.8, y: 0.34, r: 0.21 };
let storm = false, wasUp = false;
function look() {
  const y = scrollY, h = innerHeight; root.classList.toggle("first", y < h * 0.45);
  let m; if (wide.matches) { const t = soft(clamp(y / (h * 0.8))), s = soft(clamp(at($("p5")).hit * 1.4)); m = { x: mix(HERO.x, SIDE.x, t), y: HERO.y, r: mix(HERO.r, SIDE.r, t) }; m = { x: mix(m.x, 0.84, s), y: mix(m.y, 0.3, s), r: mix(m.r, 0.24, s) }; } else m = { x: 0.77, y: 0.3, r: 0.17 };
  const f = at($("read")), v = h / Math.max(1, night.ground), grow = CALM ? 0 : soft(clamp(f.run / 0.34)) * (1 - soft(clamp((f.run - 0.76) / 0.24)));
  if (grow > 0) { const a = $("night"), far = Math.hypot(a.width / a.height, 1) * 0.62; m = { x: mix(m.x, 0.5, grow), y: mix(m.y, 0.5, grow), r: mix(Math.min(m.r, wide.matches ? 9 : a.width * 0.24 / a.height), far, grow * grow), wide: true }; }
  night.moon = m; root.classList.toggle("quiet", grow > 0.05); const up = CALM || (grow > 0.9 && v > 0); if (up !== wasUp) { wasUp = up; $("read").classList.toggle("up", up);  finale(); }
  const list = [...document.querySelectorAll(".open, .window, .post, .finale")], now = list.find((e) => { const r = e.getBoundingClientRect(); return r.top <= h * 0.5 && r.bottom > h * 0.5; });
  if (now && now !== cur) { cur = now; arrive(now); }
  zoom();
}
function arrive(s) { night.rain = s.id === "p3" || (s.id === "p2" && storm); if (s.id === "done" && !CALM && on) { lanes.cheer(); feel("done"); for (let i = 0; i < 9; i++) setTimeout(() => night.burst(0.08 + Math.random() * 0.86, 0.12 + Math.random() * 0.4), i * 420); } else if (mood === "done") feel(on ? "run" : "idle"); if (s.id === "get") setTimeout(() => night.fall(), 500); }
function finale() { const yes = on; if (yes === mark) return; mark = yes; $("kanji").textContent = yes ? "既読" : "未読"; $("read").classList.toggle("unread", !yes); $("end-word").textContent = yes ? "Already read." : "Not read yet."; $("end-line").textContent = yes ? "既読 is the mark on what has been read. It's the name of the app, and now it's true of this page." : "未読 is the mark on what hasn't been read. Press Translate, and it changes."; }

/* The page's town and the town in the app's window are the same drawing, so one can turn into the other */
const app = $("app"), title = document.querySelector("#window h2");
function zoom() {
  if (CALM) return; const s = $("window").getBoundingClientRect(), v = innerHeight - document.querySelector(".bar").offsetHeight; if (s.top > innerHeight || s.bottom < 0) return root.classList.remove("away");
  const k = night.px / 4, lead = s.top > 0 ? 0 : clamp(-s.top / (s.height - v)), t = soft(clamp((lead - 0.06) / 0.74)), left = wide.matches ? parseFloat(getComputedStyle(title).left) : parseFloat(getComputedStyle(root).fontSize) * 1.1, room = innerWidth - left - (wide.matches ? parseFloat(getComputedStyle(document.querySelector(".top")).paddingRight) : left), head = title.offsetTop + title.offsetHeight + 22;
  const S = Math.min(room / 2200, (v - head - 26) / 1280), size = k * Math.pow(S / k, t), u = (size - k) / (S - k || 1), x = mix(-524 * k, left, u), y = mix(night.ground - 160 * k, wide.matches ? head : Math.max(head, (v + head - 1280 * S) / 2.4), u);
  app.style.transform = `translate(${x}px, ${y - Math.max(0, s.top)}px) scale(${size})`; app.style.opacity = s.top > 0 ? 0 : clamp(lead / 0.05); app.classList.toggle("crisp", size > 0.9); title.style.opacity = clamp((t - 0.82) / 0.12); app.style.boxShadow = u > 0.3 ? `0 0 0 ${3 / size}px #716083` : "none"; root.classList.toggle("away", lead > 0.05 && u < 0.97);
}
let owed = false, slow = 0; function scrolled() { if (owed) return; owed = true; requestAnimationFrame((t) => { owed = false; look(); if (t - slow > 160) { slow = t; passed(); } }); } addEventListener("scroll", () => { scrolled(); clearTimeout(scrolled.t); scrolled.t = setTimeout(passed, 200); }, { passive: true }); addEventListener("resize", scrolled);

/* Boxes drop in the first time they are reached */
if (!CALM) { const land = (s) => { const b = s.querySelector(".box"); if (b.dataset.landed) return; b.dataset.landed = "1"; o.unobserve(s); b.classList.remove("soon"); b.classList.add("drop"); b.addEventListener("animationend", (e) => { if (e.target === b) b.classList.remove("drop"); }); }, o = new IntersectionObserver((l) => l.forEach((x) => { if (x.isIntersecting) land(x.target); }), { rootMargin: "0px 0px -22% 0px" }); document.querySelectorAll(".post").forEach((s) => { s.addEventListener("focusin", () => land(s), { once: true }); if (s.getBoundingClientRect().top > innerHeight * 0.8) s.querySelector(".box").classList.add("soon"); o.observe(s); }); }

/* ---------- >>1 the engines ---------- */
let engine = 3; const word = (t) => (on ? t : ENGINES_JA[t] || t);
function engineFacts() { document.querySelectorAll("[data-fact]").forEach((d) => { d.textContent = word(ENGINES[engine][d.dataset.fact]); d.lang = on ? "en" : "ja"; }); }
function pick(i) { engine = i; $("found").lastElementChild.textContent = ENGINES[i][0] + " · ready"; engineFacts(); [...$("names").children].forEach((b, k) => b.setAttribute("aria-pressed", k === i)); }
$("names").replaceChildren(...ENGINES.map((e, i) => { const b = el("button", "", e[1]); b.onclick = () => pick(i); return b; }));
$("browse").onclick = () => pick((engine + 1 + Math.floor(Math.random() * 20)) % 22);

/* ---------- >>2 the log, at the measured speed ---------- */
const LINES = [["おはようございます、先輩。", "Good morning, senpai."], ["今日もいい天気ですね。駅まで一緒に歩きませんか？", "Nice weather again today. Shall we walk to the station together?"], ["傘、持ってきましたか？", "Did you bring an umbrella?"], ["大丈夫です。天気予報を見てきましたから。", "I'm fine. I checked the forecast before I left."], ["……降ってきましたね。", "...It's started raining."], ["予報、外れたみたいです。", "It looks like the forecast was wrong."], ["私の傘に入りますか？", "Do you want to share my umbrella?"], ["そんなに笑わないでください。", "Please don't laugh that much."], ["猫が屋根の上にいますよ。", "There's a cat on the roof."], ["ずっとこっちを見ていますね。", "It's been watching us the whole time."]];
let n = 0, wait = 60000 / 91, seen = false;
function post() { const [ja, en] = LINES[n % LINES.length], li = el("li", on && CALM ? "done" : ""); li.append(el("i", "", ">>" + (n + 7)), el("span", "", ja), el("b", "", en)); li.children[1].lang = "ja"; $("log").append(li); while ($("log").childElementCount > 16) $("log").firstChild.remove(); if (n % LINES.length === 4 && n > 4) { storm = true; if (cur && cur.id === "p2") night.rain = true; } n++; return li; }
function log() { [...$("log").children].forEach((li, i) => { if (!on) li.classList.remove("done"); else setTimeout(() => { if (on) li.classList.add("done"); }, CALM ? 0 : 500 + i * 70); }); }
$("log").replaceChildren(); for (let i = 0; i < 12; i++) post();
new IntersectionObserver(([e]) => { seen = e.isIntersecting; }).observe($("log"));
(function next() { setTimeout(() => { if (seen && !CALM && !document.hidden) { const li = post(); setTimeout(() => { if (on) li.classList.add("done"); }, wait * 0.45); } next(); }, wait); })();
function memory() { const m = +$("memory").value, rate = Math.round(m <= 12 ? 98 - (m - 6) * 7 / 6 : 91 - (m - 12) * 9 / 12); wait = 60000 / rate; $("mem").textContent = on ? `Memory: ${m} earlier lines, about ${rate} lines a minute` : `記憶：前の${m}行。1分に約${rate}行`; $("mem").lang = on ? "en" : "ja"; $("memory").style.setProperty("--at", (m - 6) / 18 * 100 + "%"); }
$("memory").oninput = memory;

/* ---------- >>3 to >>8 ---------- */
let who = $("cast").children[0]; const about = () => { const u = $("umbrella"); if (u.querySelector("mark")) { u.querySelector("mark").textContent = who.dataset.w; u.querySelector("u").textContent = who.dataset.o; } };
hooks.umbrella = about; $("cast").onclick = (e) => { const b = e.target.closest("button"); if (!b) return; who = b; [...$("cast").children].forEach((x) => x.setAttribute("aria-pressed", x === b)); about(); };
const fit = $("fit"); let later;
function measure() { clearTimeout(later); fit.classList.remove("measure"); void fit.offsetWidth; fit.classList.add("measure"); setTimeout(() => { fit.classList.remove("over"); fit.dataset.size = `letters=${Math.floor((fit.clientWidth * 0.92) / (parseFloat(getComputedStyle(fit).fontSize) / 2))}`; }, CALM ? 0 : 700); }
hooks.long = (english) => { clearTimeout(later); fit.classList.toggle("over", english); fit.dataset.size = ""; if (english) later = setTimeout(() => { if (reading) measure(); }, 3600); };
$("measure").onclick = () => { if (!on) return translate(false); if (fit.classList.contains("over")) measure(); else hooks.long(true); };
let said = null; function verdict() { const t = $("told"), ok = said; t.lang = on ? "en" : "ja"; t.textContent = ok === null ? "" : on ? (ok ? "Right. デパート is a department store. テパート is nothing at all." : "That's the slip. テパート isn't a word. デパート is a department store.") : (ok ? "正解。テパートという言葉はありません。" : "それがよくあるミスです。テパートという言葉はありません。"); }
$("twins").onclick = (e) => { const b = e.target.closest("button"); if (!b) return; said = b.dataset.ok === "1"; [...$("twins").children].forEach((x) => { x.className = x.dataset.ok === "1" ? "yes" : "no"; }); verdict(); };
const cut = $("cut"), shot = $("shot"); let slid = false; const slice = (v) => { cut.value = v; shot.style.setProperty("--cut", v); };
cut.oninput = () => { slid = true; slice(cut.value); };
new IntersectionObserver(([e]) => { if (!e.isIntersecting || slid || !on) return; slid = true; if (CALM) return slice(55); let v = 0; const t = setInterval(() => { v += 5; slice(v <= 100 ? v : 200 - v); if (v >= 145) clearInterval(t); }, 45); cut.addEventListener("pointerdown", () => clearInterval(t), { once: true }); }, { threshold: 0.75 }).observe(shot);
const CARDS = [[4, "VNTL Gemma 2B", "2.8 GB", "For small cards. The 33 MB text reader runs on the processor, and measures the message box for you.", "小さいグラフィックボード向け。文字を読む33MBのモデルはCPUで動き、文字枠の幅を測ります。"], [8, "VNTL Llama 8B", "5.7 GB", "The default. Gemma 3 12B adds menus and genders. It's slower on 8 GB, and the two take turns.", "標準のモデル。Gemma 3 12Bを足すと、メニューと性別も扱えます。8GBでは遅めで、二つは交代で動きます。"], [12, "All in one", "20.3 GB", "The set tested together: VNTL Llama 8B for the story, Gemma 3 12B and Qwen 2.5 VL 7B for menus, the text reader, fonts and LaMa.", "まとめて試したセット。物語はVNTL Llama 8B、メニューはGemma 3 12BとQwen 2.5 VL 7B。文字を読むモデル、フォント、LaMaも入っています。"], [16, "VNTL Gemma 27B", "13.4 GB", "A much larger model for the story. Gemma 3 12B does the menus, 8.2 GB more.", "物語用の、ずっと大きなモデル。メニューはGemma 3 12B（8.2GB）で。"], [24, "VNTL Gemma 27B, finer", "19.4 GB", "The strongest here, less compressed. Gemma 3 12B does the menus, 8.2 GB more.", "ここで一番強いモデル。メニューはGemma 3 12B（8.2GB）で。"]];
let mine = 1; function card() { const [, name, size, en, ja] = CARDS[mine], p = el("p", "", on ? en : ja); p.lang = on ? "en" : "ja"; $("fits").replaceChildren(el("b", "", name), el("span", "tag ok", size), p); [...$("gb").children].forEach((b, i) => b.setAttribute("aria-pressed", i === mine)); }
CARDS.forEach((c, i) => { const b = el("button", "", c[0] + " GB"); b.onclick = () => { mine = i; card(); }; $("gb").append(b); });

/* ---------- >>9 the sky answers ---------- */
function answer(t) {
  const s = t.toLowerCase(), cats = (k) => { for (let i = 0; i < k; i++) setTimeout(() => { const c = el("span", "cat"); c.style.setProperty("--k", "4px"); c.style.setProperty("--pose", [4, 1, 0, 5][i % 4]); lanes.send(c); }, i * 330); };
  if (/w{3,}|草/.test(s)) { night.grass = !night.grass; return "草"; }
  if (/good ?night|おやすみ|sleep/.test(s)) { night.lights = false; feel("idle", "zzz…"); setTimeout(() => { night.lights = true; }, 12000); return "zzz…"; }
  if (/nya|meow|cat|neko|猫|ねこ|にゃ/.test(s)) { cats(12); return "friends!!"; }
  if (/rain|umbrella|雨|傘/.test(s)) { night.rain = !night.rain; return night.rain ? "...it's started raining." : "it stopped."; }
  if (/star|wish|星|願/.test(s)) { for (let i = 0; i < 12; i++) setTimeout(() => night.fall(), i * 180); return "make a wish"; }
  if (/8{3,}|gj|おつ|乙|clap|神/.test(s)) { night.cheer(); lanes.cheer(); for (let i = 0; i < 5; i++) setTimeout(() => night.burst(0.1 + Math.random() * 0.8, 0.12 + Math.random() * 0.36), i * 260); return "8888888"; }
  if (/既読|kidoku/.test(s)) { scrollTo({ top: stops().find((x) => x.e.id === "read").y, behavior: CALM ? "instant" : "smooth" }); return "既読"; }
}
$("speak").onsubmit = (e) => { e.preventDefault(); const t = $("words").value.trim() || $("words").placeholder; lanes.say(t); const a = answer(t); if (a) speak(a); $("words").value = ""; };

/* ---------- the first moment ---------- */
$("words").addEventListener("keydown", (e) => e.stopPropagation());
const back = store.get() || (location.hash && location.hash !== "#top" && $(location.hash.slice(1)));
parts.forEach((p) => { p.on = !!back; if (!back) show(p, false); else if (p.note) show(p, true); }); if (back) { on = true; hooks.long(true); }
root.classList.remove("waiting"); parts.forEach((p) => eye.observe(p.e));
pick(3); memory(); card(); log(); finale(); feel(on ? "run" : "idle", on ? "welcome back. 既読" : undefined); if (on) speak("welcome back. 既読", 5000); buttons(); look(); tell(); if (back) setTimeout(passed, 300);
