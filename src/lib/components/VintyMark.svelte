<script>
  // Vinty işareti ("Odak"): V kolları `currentColor`, sinyal noktası Insight Amber.
  // 32 px ve altında optik olarak kalınlaştırılmış çizgi kullanılır.
  // `pulse`: noktanın yavaşça nefes alması (açılış ekranı, karşılama).
  // `mono`: nokta da `currentColor` olur (tek renkli kullanım).
  import {
    MARK_VIEWBOX,
    MARK_STROKE_PATH,
    MARK_STROKE_WIDTH,
    MARK_STROKE_WIDTH_SMALL,
    MARK_DOT,
    MARK_DOT_R_SMALL,
  } from "../brand.js";

  let { size = 28, pulse = false, mono = false, class: cls = "" } = $props();
  const small = $derived(size <= 32);
</script>

<svg class="mark {cls}" class:pulse class:mono width={size} height={size} viewBox={MARK_VIEWBOX} aria-hidden="true" focusable="false">
  <path
    d={MARK_STROKE_PATH}
    fill="none"
    stroke="currentColor"
    stroke-width={small ? MARK_STROKE_WIDTH_SMALL : MARK_STROKE_WIDTH}
    stroke-linecap="round"
    stroke-linejoin="round"
  />
  <circle class="dot" cx={MARK_DOT.cx} cy={MARK_DOT.cy} r={small ? MARK_DOT_R_SMALL : MARK_DOT.r} />
</svg>

<style>
  .mark {
    flex: none;
    display: inline-block;
    color: var(--text);
  }
  .dot {
    fill: var(--brand-signal);
    transform-origin: 51px 15px;
  }
  .mono .dot {
    fill: currentColor;
  }
  .pulse .dot {
    animation: pulse 2.8s ease-in-out infinite;
  }
  @keyframes pulse {
    0%,
    100% {
      transform: scale(1);
      opacity: 1;
    }
    50% {
      transform: scale(0.78);
      opacity: 0.75;
    }
  }
</style>
