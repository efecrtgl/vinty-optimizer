<script>
  import { t } from "../i18n.svelte.js";
  // Açılış ekranı: işaretin çevresinde dönen ince bir tarama halkası.
  import VintyMark from "./VintyMark.svelte";
  import Wordmark from "./Wordmark.svelte";
  let { status = "Hazırlanıyor…", error = null } = $props();
</script>

<div class="splash" aria-busy={!error} role="status">
  <div class="emblem">
    <svg class="ring" viewBox="0 0 120 120" aria-hidden="true">
      <circle cx="60" cy="60" r="54" class="track" />
      {#if !error}<circle cx="60" cy="60" r="54" class="sweep" />{/if}
    </svg>
    <VintyMark size={54} pulse={!error} />
  </div>
  <div class="name"><Wordmark height={17} product /></div>
  <p class:err={!!error}>{error ?? status}</p>
  {#if error}<button class="btn" onclick={() => location.reload()}>{t("app.retry")}</button>{/if}
</div>

<style>
  .splash {
    height: 100vh;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 18px;
    text-align: center;
    padding: 24px;
  }
  .emblem {
    position: relative;
    width: 120px;
    height: 120px;
    display: grid;
    place-items: center;
  }
  .ring {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  .track {
    fill: none;
    stroke: var(--border);
    stroke-width: 1.5;
  }
  .sweep {
    fill: none;
    stroke: var(--text);
    stroke-width: 1.5;
    stroke-linecap: round;
    stroke-dasharray: 60 280;
    transform-origin: 60px 60px;
    animation: spin 1.6s var(--ease) infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  .name {
    display: flex;
    color: var(--text);
  }
  p {
    color: var(--text-3);
    font-size: 13px;
    max-width: 480px;
  }
  p.err {
    color: var(--text);
  }
</style>
