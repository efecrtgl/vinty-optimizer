<script>
  // Boş durumlar ve tarama ekranları için Vinty işaretine dayalı sahne.
  //  - "sleep": soluk işaret, sönük nokta (boş durum)
  //  - "watch": işaretin çevresinde dönen tarama halkası, nabız atan nokta (tarama sürüyor)
  //  - "happy": işaret + onay rozeti (başarılı)
  import { MARK_STROKE_PATH, MARK_STROKE_WIDTH, MARK_DOT } from "../brand.js";

  let { mood = "sleep", size = 120 } = $props();
</script>

<svg width={size} height={size * 0.75} viewBox="0 0 160 120" aria-hidden="true" class="scene {mood}">
  <ellipse cx="80" cy="110" rx="46" ry="4" class="shadow" />
  {#if mood === "watch"}
    <circle cx="80" cy="56" r="46" class="track" />
    <circle cx="80" cy="56" r="46" class="sweep" />
  {/if}
  <g transform="translate(48 24)">
    <path
      class="arms"
      d={MARK_STROKE_PATH}
      fill="none"
      stroke-width={MARK_STROKE_WIDTH}
      stroke-linecap="round"
      stroke-linejoin="round"
    />
    <circle class="dot" cx={MARK_DOT.cx} cy={MARK_DOT.cy} r={MARK_DOT.r} />
  </g>
  {#if mood === "happy"}
    <circle cx="124" cy="34" r="13" class="badge-bg" />
    <path class="check" d="M118 34 l4 4 8 -8" />
  {/if}
</svg>

<style>
  .scene {
    display: block;
    margin: 0 auto;
  }
  .shadow {
    fill: var(--surface-3);
  }
  .arms {
    stroke: var(--text-3);
  }
  .dot {
    fill: var(--brand-signal);
    transform-origin: 51px 15px;
  }
  .sleep .arms {
    opacity: 0.55;
  }
  .sleep .dot {
    fill: var(--text-3);
    opacity: 0.45;
  }
  .watch .dot {
    animation: pulse 1.6s ease-in-out infinite;
  }
  .track {
    fill: none;
    stroke: var(--border);
    stroke-width: 1.5;
  }
  .sweep {
    fill: none;
    stroke: var(--text-3);
    stroke-width: 1.5;
    stroke-linecap: round;
    stroke-dasharray: 48 260;
    transform-origin: 80px 56px;
    animation: spin 1.8s linear infinite;
  }
  .badge-bg {
    fill: var(--good-soft);
    stroke: var(--good);
    stroke-width: 1.5;
  }
  .check {
    fill: none;
    stroke: var(--good);
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  @keyframes pulse {
    0%,
    100% {
      transform: scale(1);
    }
    50% {
      transform: scale(0.7);
    }
  }
</style>
