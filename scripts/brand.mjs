// Vinty marka varlıklarını src/lib/brand.js geometrisinden üretir (SVG).
//
// Kullanım: node scripts/brand.mjs
// PNG, ICO ve Tauri simge seti bu SVG'lerden üretilir (bkz. docs/MARKA.md).
import { writeFileSync, mkdirSync } from "node:fs";

import {
  MARK_STROKE_PATH,
  MARK_STROKE_WIDTH,
  MARK_STROKE_WIDTH_SMALL,
  MARK_DOT,
  MARK_DOT_R_SMALL,
  COLORS as C,
  WORDMARK_VINTY as V,
  WORDMARK_OPTIMIZER as O,
  LOCKUP as L,
} from "../src/lib/brand.js";

const out = new URL("../assets/brand/", import.meta.url);
const w = (name, s) => {
  const url = new URL(name, out);
  mkdirSync(new URL(".", url), { recursive: true });
  writeFileSync(url, s);
};

const svg = (vb, body, label) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${vb}" role="img" aria-label="${label}">${body}</svg>\n`;

/** İşaret (64×64 koordinatlarında). */
const mark = (arms, dot, small = false) =>
  `<path d="${MARK_STROKE_PATH}" fill="none" stroke="${arms}" stroke-width="${small ? MARK_STROKE_WIDTH_SMALL : MARK_STROKE_WIDTH}" stroke-linecap="round" stroke-linejoin="round"/>` +
  `<circle cx="${MARK_DOT.cx}" cy="${MARK_DOT.cy}" r="${small ? MARK_DOT_R_SMALL : MARK_DOT.r}" fill="${dot}"/>`;

const text = (wm, x, baseline, scale, fill) =>
  `<path d="${wm.d}" fill="${fill}" transform="translate(${(x - wm.xMin * scale).toFixed(2)} ${(baseline - 100 * scale).toFixed(2)}) scale(${scale})"/>`;

const logo = (arms, dot, word) => mark(arms, dot) + text(V, L.vinty.x, L.vinty.baseline, L.vinty.scale, word);

const lockup = (arms, dot, word, divider, product) =>
  logo(arms, dot, word) +
  `<line x1="${L.divider.x}" y1="${L.divider.y1}" x2="${L.divider.x}" y2="${L.divider.y2}" stroke="${divider}" stroke-width="${L.divider.width}" stroke-linecap="round"/>` +
  text(O, L.optimizer.x, L.optimizer.baseline, L.optimizer.scale, product);

const dark = { arms: C.white, dot: C.amber, word: C.white, divider: "#3F3F46", product: C.zinc400 };
const light = { arms: C.ink, dot: C.amberStrong, word: C.ink, divider: "#D4D4D8", product: "#52525B" };

// 1. İşaret
w("logo/vinty-mark-on-dark.svg", svg("0 0 64 64", mark(dark.arms, dark.dot), "Vinty"));
w("logo/vinty-mark-on-light.svg", svg("0 0 64 64", mark(light.arms, light.dot), "Vinty"));
w("logo/vinty-mark-white.svg", svg("0 0 64 64", mark(C.white, C.white), "Vinty"));
w("logo/vinty-mark-black.svg", svg("0 0 64 64", mark(C.ink, C.ink), "Vinty"));

// 2. Ana marka logosu: işaret + Vinty
w("logo/vinty-logo-on-dark.svg", svg(`0 0 ${L.widthLogo} ${L.height}`, logo(dark.arms, dark.dot, dark.word), "Vinty"));
w("logo/vinty-logo-on-light.svg", svg(`0 0 ${L.widthLogo} ${L.height}`, logo(light.arms, light.dot, light.word), "Vinty"));
w("logo/vinty-logo-white.svg", svg(`0 0 ${L.widthLogo} ${L.height}`, logo(C.white, C.white, C.white), "Vinty"));
w("logo/vinty-logo-black.svg", svg(`0 0 ${L.widthLogo} ${L.height}`, logo(C.ink, C.ink, C.ink), "Vinty"));

// 3. Ürün kilidi: işaret + Vinty | Optimizer
const vbLock = `0 0 ${L.widthLockup} ${L.height}`;
w("logo/vinty-optimizer-lockup-on-dark.svg", svg(vbLock, lockup(dark.arms, dark.dot, dark.word, dark.divider, dark.product), "Vinty Optimizer"));
w("logo/vinty-optimizer-lockup-on-light.svg", svg(vbLock, lockup(light.arms, light.dot, light.word, light.divider, light.product), "Vinty Optimizer"));
w("logo/vinty-optimizer-lockup-white.svg", svg(vbLock, lockup(C.white, C.white, C.white, C.white, C.white), "Vinty Optimizer"));
w("logo/vinty-optimizer-lockup-black.svg", svg(vbLock, lockup(C.ink, C.ink, C.ink, C.ink, C.ink), "Vinty Optimizer"));

// 4. Uygulama simgesi (1024). Büyük boyutlar için ana çizim, 16–32 px için
//    işaretin kalınlaştırılmış ve büyütülmüş optik çeşidi.
const tile = (id, r) =>
  `<defs><linearGradient id="${id}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#1A1A1F"/><stop offset="1" stop-color="#0B0B0D"/></linearGradient></defs>` +
  `<rect x="0" y="0" width="1024" height="1024" rx="${r}" fill="url(#${id})"/>` +
  `<rect x="6" y="6" width="1012" height="1012" rx="${r - 6}" fill="none" stroke="#FFFFFF" stroke-opacity="0.09" stroke-width="4"/>`;
w(
  "icons/vinty-optimizer-app-icon.svg",
  svg("0 0 1024 1024", tile("g", 232) + `<g transform="translate(125 131) scale(12)">${mark(C.white, C.amber)}</g>`, "Vinty Optimizer"),
);
w(
  "icons/vinty-optimizer-app-icon-small.svg",
  svg("0 0 1024 1024", tile("g", 200) + `<g transform="translate(58 70) scale(14)">${mark(C.white, C.amber, true)}</g>`, "Vinty Optimizer"),
);
w(
  "icons/vinty-optimizer-app-icon-light.svg",
  svg(
    "0 0 1024 1024",
    `<rect width="1024" height="1024" rx="232" fill="#FFFFFF"/><rect x="2" y="2" width="1020" height="1020" rx="230" fill="none" stroke="#000" stroke-opacity="0.08" stroke-width="4"/>` +
      `<g transform="translate(125 131) scale(12)">${mark(C.ink, C.amberStrong)}</g>`,
    "Vinty Optimizer",
  ),
);

console.log("Vinty SVG varlıkları üretildi: assets/brand/{logo,icons}/");
