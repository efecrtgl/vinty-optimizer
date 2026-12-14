<script>
  // Disk Analizi > Dosya türleri: tüm uzantılar, büyükten küçüğe; arama,
  // kategori filtresi, önceki taramaya göre değişim ve uzantı ayrıntısı.
  import Icon from "./Icon.svelte";
  import PathActions from "./PathActions.svelte";
  import { api } from "../api.js";
  import { toast } from "../state.svelte.js";
  import { bytes, signedBytes, num, pct, ago, dateTime, errMsg, categoryLabel, CATEGORY_LABELS } from "../format.js";

  let { summary } = $props();

  let exts = $state([]);
  let baseline = $state(null);
  let query = $state("");
  let category = $state("");
  let sort = $state("size");
  let limit = $state(50);
  let openExt = $state(null);
  let detail = $state(null);
  let detailError = $state(null);

  $effect(() => {
    // Yeni bir tarama geldiğinde yeniden yükle.
    void summary.startedAt;
    load();
  });

  async function load() {
    openExt = null;
    detail = null;
    try {
      const [list, base] = await Promise.all([api.scanExts(), summary.status === "complete" ? api.scanExtBaseline() : Promise.resolve(null)]);
      exts = list;
      baseline = base;
    } catch (e) {
      toast("error", "Uzantılar yüklenemedi", errMsg(e));
    }
  }

  const prev = $derived(new Map((baseline?.exts ?? []).map((e) => [e.ext, e])));
  /** Önceki taramadaki boyut; uzantı orada yoksa ve önceki tarama tam listeyi kapsıyorsa 0. */
  function delta(e) {
    if (!baseline) return null;
    const p = prev.get(e.ext);
    if (p) return e.size - p.size;
    // Anlık görüntüler en büyük 300 uzantıyı saklar; listede olmayan küçük bir uzantı yeni olmayabilir.
    return baseline.exts.length < 300 ? e.size : null;
  }

  const rows = $derived.by(() => {
    const q = query.trim().toLowerCase().replace(/^\./, "");
    let r = exts.filter((e) => (!category || e.category === category) && (!q || e.ext.includes(q)));
    if (sort === "count") r = [...r].sort((a, b) => b.count - a.count);
    else if (sort === "growth") r = [...r].sort((a, b) => (delta(b) ?? -Infinity) - (delta(a) ?? -Infinity));
    return r;
  });
  const shownSize = $derived(rows.reduce((a, e) => a + e.size, 0));
  const total = $derived(summary.totalSize || 1);
  const maxSize = $derived(rows[0] ? Math.max(...rows.slice(0, limit).map((e) => e.size)) : 1);

  async function toggle(e) {
    if (openExt === e.ext) {
      openExt = null;
      return;
    }
    openExt = e.ext;
    detail = null;
    detailError = null;
    try {
      detail = await api.scanExtDetail(e.ext);
    } catch (err) {
      detailError = errMsg(err);
    }
  }

  async function exportCsv() {
    try {
      const path = await api.scanExtsExport();
      toast("success", "Uzantı listesi dışa aktarıldı", path, 8000);
      api.reveal(path).catch(() => {});
    } catch (e) {
      toast("error", "Dışa aktarılamadı", errMsg(e));
    }
  }

  const label = (ext) => (ext ? "." + ext : "(uzantısız)");
</script>

<section class="card ext">
  <div class="head">
    <div>
      <h2>Uzantılar</h2>
      <p class="tiny faint">
        {num(exts.length)} farklı uzantı · gösterilen {num(rows.length)} uzantı {bytes(shownSize)} ({pct((shownSize / total) * 100)})
        {#if baseline}· değişim, <span title={dateTime(baseline.ts)}>{ago(baseline.ts)}</span> yapılan taramaya göre{/if}
      </p>
    </div>
    <span class="spacer"></span>
    <input class="input" placeholder="Uzantı ara, ör. mp4" bind:value={query} aria-label="Uzantı ara" />
    <select class="select" bind:value={category} aria-label="Kategori">
      <option value="">Tüm kategoriler</option>
      {#each Object.entries(CATEGORY_LABELS) as [k, v]}<option value={k}>{v}</option>{/each}
    </select>
    <select class="select" bind:value={sort} aria-label="Sıralama">
      <option value="size">Boyuta göre</option>
      <option value="count">Dosya sayısına göre</option>
      {#if baseline}<option value="growth">Büyümeye göre</option>{/if}
    </select>
    <button class="btn sm" onclick={exportCsv} disabled={!exts.length}><Icon name="download" size={12} /> CSV</button>
  </div>

  <div class="table-wrap">
    <table class="data">
      <thead>
        <tr>
          <th>Uzantı</th><th>Kategori</th><th class="r">Dosya</th><th class="r">Ortalama</th><th class="bar-h">Toplam boyut</th><th class="r">Pay</th>
          {#if baseline}<th class="r">Değişim</th>{/if}
        </tr>
      </thead>
      <tbody>
        {#each rows.slice(0, limit) as e (e.ext)}
          {@const d = delta(e)}
          <tr class="click" class:open={openExt === e.ext} onclick={() => toggle(e)} aria-expanded={openExt === e.ext}>
            <td class="mono"><Icon name={openExt === e.ext ? "chevronDown" : "chevronRight"} size={11} /> {label(e.ext)}</td>
            <td class="small muted">{categoryLabel(e.category)}</td>
            <td class="r num">{num(e.count)}</td>
            <td class="r num small muted">{bytes(e.count ? e.size / e.count : 0)}</td>
            <td class="bar-c">
              <span class="bar"><span style="width:{Math.max(1, (e.size / maxSize) * 100)}%"></span></span>
              <span class="num">{bytes(e.size)}</span>
            </td>
            <td class="r num small muted">{pct((e.size / total) * 100)}</td>
            {#if baseline}
              <td class="r num small" class:up={d > 0} class:down={d < 0}>{d == null ? "—" : d === 0 ? "0" : signedBytes(d)}</td>
            {/if}
          </tr>
          {#if openExt === e.ext}
            <tr class="detail">
              <td colspan={baseline ? 7 : 6}>
                {#if detailError}
                  <p class="small warnt">{detailError}</p>
                {:else if !detail}
                  <p class="tiny faint">Yükleniyor…</p>
                {:else}
                  <div class="dgrid">
                    <div>
                      <h3 class="small">En çok bulunduğu klasörler</h3>
                      <p class="tiny faint">Klasörün doğrudan içerdiği {label(e.ext)} dosyaları</p>
                      <ul>
                        {#each detail.dirs as dir}
                          <li><span class="path ellipsis" title={dir.path}>{dir.path}</span><span class="tiny faint num">{num(dir.count)} dosya</span><span class="num small">{bytes(dir.size)}</span><PathActions path={dir.path} /></li>
                        {/each}
                      </ul>
                    </div>
                    <div>
                      <h3 class="small">En büyük dosyalar</h3>
                      <p class="tiny faint">İlk {num(detail.files.length)} dosya</p>
                      <ul>
                        {#each detail.files as f}
                          <li><span class="path ellipsis" title={f.path}>{f.path}</span><span class="num small">{bytes(f.size)}</span><PathActions path={f.path} /></li>
                        {/each}
                      </ul>
                    </div>
                  </div>
                {/if}
              </td>
            </tr>
          {/if}
        {/each}
      </tbody>
    </table>
  </div>
  {#if rows.length > limit}
    <div class="row"><button class="btn sm" onclick={() => (limit += 100)}>Daha fazla göster ({num(rows.length - limit)} kaldı)</button></div>
  {/if}
  {#if !baseline && summary.status === "complete"}
    <p class="tiny faint">Uzantı büyümesi, aynı konum ikinci kez tam olarak tarandığında gösterilir.</p>
  {/if}
</section>

<style>
  .ext {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .head .input:not(.sel) {
    width: 200px;
  }
  .sel {
    width: auto;
  }
  tr.click {
    cursor: pointer;
  }
  tr.click:hover,
  tr.open {
    background: var(--surface-2, rgba(127, 127, 127, 0.06));
  }
  .bar-h {
    width: 30%;
  }
  .bar-c {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .bar {
    flex: 1;
    height: 6px;
    border-radius: 3px;
    background: var(--border);
    overflow: hidden;
  }
  .bar span {
    display: block;
    height: 100%;
    background: var(--text-2);
  }
  .up {
    font-weight: 600;
  }
  .down {
    color: var(--text-3);
  }
  .detail td {
    padding: 10px 12px 14px;
  }
  .dgrid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 16px;
  }
  .dgrid h3 {
    margin: 0;
  }
  .dgrid ul {
    list-style: none;
    padding: 0;
    margin: 6px 0 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .dgrid li {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .dgrid .path {
    flex: 1;
    min-width: 0;
  }
  @media (max-width: 1100px) {
    .dgrid {
      grid-template-columns: 1fr;
    }
  }
</style>
