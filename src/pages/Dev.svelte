<script>
  import { onMount } from "svelte";
  import PageHeader from "../lib/components/PageHeader.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import EmptyState from "../lib/components/EmptyState.svelte";
  import JobPanel from "../lib/components/JobPanel.svelte";
  import RiskBadge from "../lib/components/RiskBadge.svelte";
  import Dialog from "../lib/components/Dialog.svelte";
  import FolderPicker from "../lib/components/FolderPicker.svelte";
  import PathActions from "../lib/components/PathActions.svelte";
  import MarkScene from "../lib/components/MarkScene.svelte";
  import { api } from "../lib/api.js";
  import { jobs, registerJob, onJobDone, toast, app, go, saveSettings } from "../lib/state.svelte.js";
  import { bytes, num, ago, dateTime, errMsg } from "../lib/format.js";

  let scan = $state(null);
  let root = $state(app.settings?.devLastRoot || "");
  let tab = $state("projects");
  let selected = $state(new Set());
  let open = $state(new Set());
  let query = $state("");
  let staleOnly = $state(false);
  let sort = $state("size");
  let previewOpen = $state(false);
  let ack = $state(false);
  let report = $state(null);

  const scanJob = $derived(jobs["dev-scan"]);
  const cleanJob = $derived(jobs["dev-clean"]);
  const mode = $derived(app.settings?.devDeleteMode ?? "delete");
  const staleDays = $derived(app.settings?.devStaleDays ?? 90);

  onMount(() => {
    api
      .devScanResult()
      .then((s) => {
        scan = s;
        if (s && !root) root = s.root;
      })
      .catch((e) => toast("error", "Son tarama okunamadı", errMsg(e)));
    if (!root) root = app.info?.disks?.[0]?.mount ?? "C:\\";
    const a = onJobDone("dev-scan", async (d) => {
      if (d.status === "failed") toast("error", "Tarama başarısız", d.message ?? undefined);
      scan = await api.devScanResult();
      selected = new Set();
    });
    const b = onJobDone("dev-clean", async (d) => {
      report = d.summary;
      selected = new Set();
      scan = await api.devScanResult();
      if (report?.cancelled) toast("warning", "Temizlik iptal edildi", `${bytes(report.totalBytes)} boşaltıldı.`);
      else if (report) toast(report.failed ? "warning" : "success", "Temizlik tamamlandı", `${bytes(report.totalBytes)} ${report.mode === "recycle" ? "Geri Dönüşüm Kutusu'na taşındı" : "boşaltıldı"}.`);
    });
    return () => {
      a();
      b();
    };
  });

  async function start() {
    report = null;
    try {
      registerJob("dev-scan", await api.devScanStart(root.trim()));
      if (app.settings) app.settings.devLastRoot = root.trim();
    } catch (e) {
      toast("error", "Tarama başlatılamadı", errMsg(e));
    }
  }

  async function run() {
    previewOpen = false;
    try {
      registerJob("dev-clean", await api.devClean([...selected], mode));
    } catch (e) {
      toast("error", "Temizlik başlatılamadı", errMsg(e));
    }
  }

  const cutoff = $derived(scan ? scan.createdAt - staleDays * 86400 : 0);
  const isStale = (p) => p.lastActivity > 0 && p.lastActivity < cutoff;

  const projects = $derived.by(() => {
    const q = query.trim().toLowerCase();
    let list = (scan?.projects ?? []).filter(
      (p) => (!staleOnly || isStale(p)) && (!q || p.path.toLowerCase().includes(q) || p.ecosystems.some((e) => e.toLowerCase().includes(q))),
    );
    if (sort === "activity") list = [...list].sort((a, b) => (a.lastActivity || Infinity) - (b.lastActivity || Infinity));
    else if (sort === "name") list = [...list].sort((a, b) => a.name.localeCompare(b.name, "tr"));
    return list;
  });
  const stale = $derived((scan?.projects ?? []).filter(isStale));
  const staleSize = $derived(stale.reduce((a, p) => a + p.size, 0));

  const allItems = $derived([...(scan?.projects ?? []).flatMap((p) => p.items.map((it) => ({ ...it, project: p }))), ...(scan?.global ?? []).map((it) => ({ ...it, project: null }))]);
  const chosen = $derived(allItems.filter((i) => selected.has(i.id)));
  const chosenBytes = $derived(chosen.reduce((a, b) => a + b.size, 0));
  const needsAck = $derived(chosen.some((i) => i.risk !== "safe"));
  const anyRunning = $derived(chosen.some((i) => i.running.length));

  function toggle(id, on) {
    const s = new Set(selected);
    on ? s.add(id) : s.delete(id);
    selected = s;
  }
  function toggleProject(p, on) {
    const s = new Set(selected);
    for (const it of p.items) {
      if (on && it.risk === "safe") s.add(it.id);
      if (!on) s.delete(it.id);
    }
    selected = s;
  }
  const projectState = (p) => {
    const n = p.items.filter((i) => selected.has(i.id)).length;
    return n === 0 ? "none" : n === p.items.length ? "all" : "some";
  };
  function toggleOpen(path) {
    const s = new Set(open);
    s.has(path) ? s.delete(path) : s.add(path);
    open = s;
  }
  function selectStale() {
    const s = new Set(selected);
    for (const p of stale) for (const it of p.items) if (it.risk === "safe") s.add(it.id);
    selected = s;
    staleOnly = true;
    tab = "projects";
  }

  function setMode(m) {
    saveSettings({ devDeleteMode: m });
  }
  function setStaleDays(d) {
    saveSettings({ devStaleDays: Number(d) });
  }
</script>

<PageHeader
  title="Geliştirici önbellekleri"
  subtitle="Projelerdeki node_modules, target, obj gibi yeniden oluşturulabilen klasörleri ve paket yöneticilerinin önbelleklerini bulur. Tarama hiçbir şeyi silmez; temizlik yalnızca önizleme ve onaydan sonra yapılır."
/>

<div class="card scanbar">
  <div class="grow"><FolderPicker bind:value={root} disabled={!!scanJob || !!cleanJob} placeholder="Projelerinizin bulunduğu klasör, ör. C:\Users\siz\Projeler" /></div>
  <button class="btn primary" onclick={start} disabled={!!scanJob || !!cleanJob || !root.trim()}>
    <Icon name="search" size={13} /> {scan ? "Yeniden tara" : "Taramayı başlat"}
  </button>
</div>

{#if scanJob}<JobPanel job={scanJob} title="Projeler ve önbellekler aranıyor" />{/if}
{#if cleanJob}<JobPanel job={cleanJob} title={mode === "recycle" ? "Geri Dönüşüm Kutusu'na taşınıyor" : "Siliniyor"} />{/if}

{#if report && !cleanJob}
  <section class="card report">
    <div class="rhead">
      <MarkScene mood={report.failed ? "watch" : "happy"} size={84} />
      <div>
        <h2>{report.cancelled ? "Temizlik iptal edildi" : "Temizlik raporu"}</h2>
        <p class="kpi">{bytes(report.totalBytes)}<small>{report.mode === "recycle" ? "Geri Dönüşüm Kutusu'na taşındı" : "boşaltıldı"}</small></p>
        <p class="small muted">{num(report.results.filter((r) => r.ok).length)} klasör işlendi{report.failed ? ` · ${num(report.failed)} klasör atlandı` : ""}.</p>
      </div>
    </div>
    {#if report.failed}
      <ul class="fails small">
        {#each report.results.filter((r) => !r.ok) as r}
          <li><code class="path">{r.path}</code><span class="muted">{r.error}</span></li>
        {/each}
      </ul>
    {/if}
    <div class="row"><button class="btn" onclick={() => go("history")}><Icon name="history" size={13} /> Geçmişte görüntüle</button></div>
  </section>
{/if}

{#if !scan && !scanJob}
  <div class="card">
    <EmptyState title="Henüz tarama yapılmadı" body="Projelerinizin bulunduğu klasörü seçin. Bir klasör yalnızca yanında ait olduğu projenin dosyası varsa (package.json, Cargo.toml, *.csproj …) önbellek sayılır; kendi build veya target klasörleriniz listelenmez.">
      <button class="btn primary" onclick={start} disabled={!root.trim()}><Icon name="search" size={14} /> Taramayı başlat</button>
    </EmptyState>
  </div>
{:else if scan && !scanJob}
  <div class="sumbar card">
    <div>
      <span class="faint small">Seçilen</span>
      <div class="kpi">{bytes(chosenBytes)}<small>{num(chosen.length)} öğe</small></div>
    </div>
    <div class="sep"></div>
    <div><span class="faint small">Bulunan toplam</span><div class="num">{bytes(scan.totalSize)}</div></div>
    <div><span class="faint small">Bayat projeler</span><div class="num">{num(stale.length)} · {bytes(staleSize)}</div></div>
    <div><span class="faint small">Tarama</span><div class="small" title={dateTime(scan.createdAt)}>{ago(scan.createdAt)}</div></div>
    <span class="spacer"></span>
    <div class="seg" role="radiogroup" aria-label="Silme yöntemi">
      <button role="radio" aria-checked={mode === "delete"} class:on={mode === "delete"} onclick={() => setMode("delete")}><Icon name="trash" size={12} /> Kalıcı sil</button>
      <button role="radio" aria-checked={mode === "recycle"} class:on={mode === "recycle"} onclick={() => setMode("recycle")}><Icon name="restore" size={12} /> Geri Dönüşüm Kutusu</button>
    </div>
    <button class="btn primary" disabled={!chosen.length || !!cleanJob} onclick={() => ((ack = false), (previewOpen = true))}><Icon name="broom" size={14} /> Önizle ve temizle</button>
  </div>

  {#if scan.cancelled}
    <div class="callout warn"><Icon name="alert" size={16} /><p class="small">Tarama iptal edildi; sonuçlar eksik olabilir.</p></div>
  {/if}

  <div class="tabs" role="tablist">
    <button role="tab" aria-selected={tab === "projects"} onclick={() => (tab = "projects")}>Projeler ({num(scan.projects.length)})</button>
    <button role="tab" aria-selected={tab === "global"} onclick={() => (tab = "global")}>Genel önbellekler ({num(scan.global.length)})</button>
    <button role="tab" aria-selected={tab === "vdisks"} onclick={() => (tab = "vdisks")}>Sanal diskler ({num(scan.vdisks.length)})</button>
  </div>

  {#if tab === "projects"}
    <div class="row wrap tools">
      <input class="input" placeholder="Proje veya ekosistem ara" bind:value={query} aria-label="Proje ara" />
      <label class="check"><input type="checkbox" bind:checked={staleOnly} /> <span>Yalnızca bayat projeler</span></label>
      <label class="small muted">Bayat:
        <select class="select sm" value={String(staleDays)} onchange={(e) => setStaleDays(e.currentTarget.value)} aria-label="Bayat sayılma süresi">
          {#each [30, 60, 90, 180, 365] as d}<option value={String(d)}>{d} gün dokunulmamış</option>{/each}
        </select>
      </label>
      <select class="select sm" bind:value={sort} aria-label="Sıralama">
        <option value="size">Boyuta göre</option>
        <option value="activity">En eski etkinlik önce</option>
        <option value="name">Ada göre</option>
      </select>
      <span class="spacer"></span>
      <button class="btn sm" onclick={selectStale} disabled={!stale.length}><Icon name="clock" size={12} /> Bayat projelerin güvenli önbelleklerini seç</button>
    </div>

    {#if projects.length}
      <div class="card pad-0">
        {#each projects as p (p.path)}
          {@const ps = projectState(p)}
          <div class="proj">
            <div class="prow">
              <input type="checkbox" class="cb" checked={ps === "all"} indeterminate={ps === "some"} onchange={(e) => toggleProject(p, e.currentTarget.checked)} aria-label="{p.name} projesini seç" />
              <button class="pname" onclick={() => toggleOpen(p.path)} aria-expanded={open.has(p.path)}>
                <strong class="ellipsis">{p.name}</strong>
                <Icon name={open.has(p.path) ? "chevronDown" : "chevronRight"} size={13} />
              </button>
              {#each p.ecosystems as e}<span class="badge">{e}</span>{/each}
              {#if isStale(p)}<span class="badge warn" title="Son {staleDays} günde değişiklik yok"><Icon name="clock" size={11} /> Bayat</span>{/if}
              <span class="spacer"></span>
              <span class="small muted" title={p.lastActivity ? dateTime(p.lastActivity) : "Bilinmiyor"}>{p.lastActivity ? `Son etkinlik ${ago(p.lastActivity)}` : "Etkinlik bilinmiyor"}</span>
              <span class="num size">{bytes(p.size)}</span>
            </div>
            <div class="ppath"><code class="path ellipsis" title={p.path}>{p.path}</code></div>
            {#if open.has(p.path)}
              <ul class="items">
                {#each p.items as it (it.id)}
                  <li>
                    <div class="irow">
                      <input type="checkbox" class="cb" checked={selected.has(it.id)} onchange={(e) => toggle(it.id, e.currentTarget.checked)} aria-label="{it.name} seç" />
                      <code>{it.name}</code>
                      {#if it.paths.length > 1}<span class="tiny faint">{num(it.paths.length)} klasör</span>{/if}
                      <RiskBadge risk={it.risk} />
                      {#if it.running.length}<span class="badge warn" title="Bu ekosistemin araçları çalışıyor"><Icon name="alert" size={11} /> {it.running.join(", ")} çalışıyor</span>{/if}
                      <span class="spacer"></span>
                      <span class="num small muted">{num(it.files)} dosya</span>
                      <span class="num">{bytes(it.size)}</span>
                    </div>
                    <p class="tiny muted">{it.description} Yeniden oluşturmak için: <code>{it.regen}</code></p>
                    {#if it.paths.length === 1}<div class="pa"><PathActions path={it.paths[0]} /></div>{/if}
                  </li>
                {/each}
              </ul>
            {/if}
          </div>
        {/each}
      </div>
    {:else}
      <div class="card"><EmptyState mood="happy" title={staleOnly || query ? "Filtreye uyan proje yok" : "Bu klasörde proje önbelleği bulunamadı"} body={staleOnly || query ? "Filtreleri değiştirerek tekrar deneyin." : "Seçilen klasör altında tanınan bir proje (Node.js, Rust, .NET, Python, Gradle, Maven, Flutter …) bulunamadı."} /></div>
    {/if}
  {:else if tab === "global"}
    {#if scan.global.length}
      <div class="card pad-0">
        {#each scan.global as it (it.id)}
          <div class="proj">
            <div class="prow">
              <input type="checkbox" class="cb" checked={selected.has(it.id)} onchange={(e) => toggle(it.id, e.currentTarget.checked)} aria-label="{it.name} seç" />
              <strong>{it.name}</strong>
              <span class="badge">{it.ecosystem}</span>
              <RiskBadge risk={it.risk} />
              {#if it.running.length}<span class="badge warn"><Icon name="alert" size={11} /> {it.running.join(", ")} çalışıyor</span>{/if}
              <span class="spacer"></span>
              <span class="num small muted">{num(it.files)} dosya</span>
              <span class="num size">{bytes(it.size)}</span>
            </div>
            <p class="tiny muted ppath">{it.description} {it.regen}</p>
            <div class="ppath row"><code class="path ellipsis grow" title={it.paths[0]}>{it.paths[0]}</code><PathActions path={it.paths[0]} /></div>
          </div>
        {/each}
      </div>
      <p class="tiny faint">Bu önbellekler bilgisayardaki tüm projeler tarafından ortak kullanılır. Temizlendikten sonra ilk kurulum veya derleme paketleri yeniden indirir.</p>
    {:else}
      <div class="card"><EmptyState mood="happy" title="Genel önbellek bulunamadı" body="npm, pip, Cargo, NuGet, Gradle gibi araçların kullanıcı profilindeki önbellekleri boş veya yok." /></div>
    {/if}
  {:else}
    {#if scan.vdisks.length}
      <div class="callout info"><Icon name="info" size={16} /><p class="small">WSL ve Docker'ın sanal diskleri yalnızca raporlanır; Vinty bu dosyaları <strong>asla silmez</strong>. İçlerindeki veriler silinse de dosya kendiliğinden küçülmez; aşağıdaki adımlarla küçültebilirsiniz.</p></div>
      <div class="card pad-0">
        {#each scan.vdisks as d (d.path)}
          <div class="proj">
            <div class="prow">
              <Icon name="package" size={16} />
              <strong>{d.name}</strong>
              <span class="badge">{d.kind === "wsl" ? "WSL" : "Docker"}</span>
              <span class="spacer"></span>
              <span class="small muted">Değişiklik {ago(d.modified)}</span>
              <span class="num size">{bytes(d.size)}</span>
            </div>
            <p class="small muted ppath">{d.advice}</p>
            <div class="ppath row"><code class="path ellipsis grow" title={d.path}>{d.path}</code><PathActions path={d.path} /></div>
          </div>
        {/each}
      </div>
    {:else}
      <div class="card"><EmptyState mood="happy" title="WSL veya Docker sanal diski bulunamadı" body="Bu bilgisayarda WSL dağıtımı veya Docker Desktop verisi yok." /></div>
    {/if}
  {/if}
{/if}

<Dialog bind:open={previewOpen} title="Temizlik önizlemesi" width={680}>
  <p class="muted">Aşağıdaki klasörler {mode === "recycle" ? "Geri Dönüşüm Kutusu'na taşınacak" : "kalıcı olarak silinecek"}.</p>
  <div class="pv-sum">
    <div><span class="faint tiny">Toplam</span><strong class="num">{bytes(chosenBytes)}</strong></div>
    <div><span class="faint tiny">Öğe</span><strong class="num">{num(chosen.length)}</strong></div>
    <div><span class="faint tiny">Klasör</span><strong class="num">{num(chosen.reduce((a, i) => a + i.paths.length, 0))}</strong></div>
  </div>
  <ul class="pv">
    {#each chosen as it}
      <li>
        <div class="row"><strong class="ellipsis">{it.project ? `${it.project.name} › ${it.name}` : it.name}</strong><RiskBadge risk={it.risk} /><span class="spacer"></span><span class="num small">{bytes(it.size)}</span></div>
        <p class="tiny muted">Yeniden oluşturmak için: <code>{it.regen}</code></p>
      </li>
    {/each}
  </ul>
  {#if mode === "delete"}
    <div class="callout warn"><Icon name="alert" size={16} /><p class="small">Klasörler <strong>kalıcı olarak silinecek</strong>. Hepsi yukarıdaki komutlarla yeniden oluşturulabilir; ilk kurulum veya derleme internet bağlantısı gerektirebilir ve daha uzun sürer.</p></div>
  {:else}
    <div class="callout info"><Icon name="restore" size={16} /><p class="small">Klasörler Geri Dönüşüm Kutusu'na taşınır ve oradan geri yüklenebilir. Çok sayıda küçük dosya içeren klasörlerde bu işlem uzun sürebilir; disk alanı Geri Dönüşüm Kutusu boşaltılınca açılır. Klasör kutuya sığmazsa Windows kalıcı silmeden önce sorar.</p></div>
  {/if}
  {#if anyRunning}
    <div class="callout warn" style="margin-top:8px"><Icon name="alert" size={16} /><p class="small">İlgili geliştirme araçlarından bazıları çalışıyor. Açık bir sunucu veya derleme varsa önce kapatın; kilitli dosyalar atlanır ve raporda belirtilir.</p></div>
  {/if}
  <p class="tiny faint" style="margin-top:8px">Her klasör silinmeden hemen önce yeniden doğrulanır: proje dosyası kaldırılmışsa, klasör bir bağlantıya dönüşmüşse veya korunan bir konumdaysa atlanır.</p>
  {#if needsAck}
    <label class="check ack">
      <input type="checkbox" bind:checked={ack} />
      <span>"İncelenmeli" olarak işaretlenmiş öğelerin açıklamalarını okudum ve temizlenmelerini onaylıyorum.</span>
    </label>
  {/if}
  {#snippet footer()}
    <button class="btn" onclick={() => (previewOpen = false)} data-autofocus>Vazgeç</button>
    <button class="btn danger" disabled={needsAck && !ack} onclick={run}><Icon name={mode === "recycle" ? "restore" : "trash"} size={14} /> {bytes(chosenBytes)} {mode === "recycle" ? "taşı" : "sil"}</button>
  {/snippet}
</Dialog>

<style>
  .scanbar {
    display: flex;
    gap: 10px;
    align-items: flex-start;
  }
  .grow {
    flex: 1;
    min-width: 0;
  }
  .sumbar {
    display: flex;
    align-items: center;
    gap: 22px;
    flex-wrap: wrap;
    position: sticky;
    top: 0;
    z-index: 5;
  }
  .sep {
    width: 1px;
    align-self: stretch;
    background: var(--border);
  }
  .kpi {
    font-size: 22px;
    font-weight: 650;
  }
  .kpi small {
    font-size: 12px;
    font-weight: 400;
    color: var(--text-3);
    margin-left: 6px;
  }
  .seg {
    display: inline-flex;
    border: 1px solid var(--border);
    border-radius: 8px;
    overflow: hidden;
  }
  .seg button {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 6px 10px;
    font-size: 12px;
    background: transparent;
    border: 0;
    color: var(--text-2);
    cursor: pointer;
  }
  .seg button.on {
    background: var(--text);
    color: var(--bg);
  }
  .tools {
    gap: 10px;
    align-items: center;
  }
  .tools .input:not(.sm) {
    width: 240px;
  }
  .proj {
    padding: 10px 14px;
    border-bottom: 1px solid var(--border);
  }
  .proj:last-child {
    border-bottom: none;
  }
  .prow,
  .irow {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .pname {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    background: none;
    border: 0;
    color: inherit;
    cursor: pointer;
    padding: 0;
    min-width: 0;
  }
  .ppath {
    margin: 4px 0 0 28px;
    gap: 8px;
    align-items: center;
  }
  .size {
    min-width: 80px;
    text-align: right;
    font-weight: 600;
  }
  .items {
    list-style: none;
    margin: 8px 0 0 28px;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .items li {
    padding: 8px 10px;
    border: 1px solid var(--border);
    border-radius: 8px;
  }
  .items p {
    margin: 4px 0 0 24px;
  }
  .pa {
    margin: 4px 0 0 24px;
  }
  .report .rhead {
    display: flex;
    gap: 16px;
    align-items: center;
  }
  .fails {
    list-style: none;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .fails li {
    display: flex;
    gap: 10px;
  }
  .pv-sum {
    display: flex;
    gap: 24px;
    margin: 10px 0;
  }
  .pv-sum div {
    display: flex;
    flex-direction: column;
  }
  .pv {
    list-style: none;
    padding: 0;
    margin: 0 0 10px;
    max-height: 280px;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .ack {
    margin-top: 10px;
  }
  select.sm {
    height: 30px;
    padding: 2px 8px;
    font-size: 12px;
  }
</style>
