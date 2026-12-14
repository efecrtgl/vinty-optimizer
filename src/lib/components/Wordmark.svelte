<script>
  // "Vinty" yazı işareti; `product` ile "Vinty | Optimizer" kilidi.
  // Yükseklik büyük harf yüksekliğine göre verilir (ör. 14 → "V" 14 px).
  import { WORDMARK_VINTY as V, WORDMARK_OPTIMIZER as O } from "../brand.js";

  let { height = 14, product = false } = $props();

  // Birim: büyük harf = 100. Optimizer, Vinty'nin %80'i boyutunda.
  const OPT = 0.8;
  const GAP = 46; // Vinty ile ayraç, ayraç ile Optimizer arası
  const divX = V.width + GAP;
  const optX = divX + GAP - O.xMin * OPT;
  const top = -8;
  const bottom = 132;
  const w = $derived(product ? optX + O.width * OPT + 4 : V.width + 4);
  const label = $derived(product ? "Vinty Optimizer" : "Vinty");
</script>

<svg
  class="wm"
  height={(height * (bottom - top)) / 100}
  width={(height * w) / 100}
  viewBox="{-V.xMin} {top} {w} {bottom - top}"
  role="img"
  aria-label={label}
>
  <path d={V.d} fill="currentColor" />
  {#if product}
    <line class="div" x1={divX} y1="-2" x2={divX} y2="112" stroke-width="7" />
    <path class="opt" d={O.d} transform="translate({optX} {100 - 100 * OPT}) scale({OPT})" />
  {/if}
</svg>

<style>
  .wm {
    flex: none;
    display: inline-block;
    color: var(--text);
    overflow: visible;
  }
  .div {
    stroke: var(--border-strong);
  }
  .opt {
    fill: var(--text-3);
  }
</style>
