<script lang="ts">
  import { LEGAL_EFFECTIVE_DATE, LEGAL_SECTIONS, LEGAL_VERSION } from './legal';
</script>

<div class="legal-text">
  <p class="head">
    Orbclip 使用条款与免责声明 · 版本 {LEGAL_VERSION} · 生效日期 {LEGAL_EFFECTIVE_DATE}
  </p>
  {#each LEGAL_SECTIONS as block}
    <div class="legal-section">
      <h4>{block.title}</h4>
      {#each block.body as para}
        <p>{para}</p>
      {/each}
    </div>
  {/each}
</div>

<style>
  .legal-text {
    font-size: 10.5px;
    line-height: 1.55;
    color: var(--ob-ink-soft);
  }
  .head {
    margin: 0 0 6px;
    font-weight: 700;
    color: var(--ob-ink);
  }
  .legal-section { margin: 0 0 7px; }
  .legal-section:last-child { margin-bottom: 0; }
  h4 {
    margin: 0 0 2px;
    font-size: 10.5px;
    font-weight: 700;
    color: var(--ob-blue-deep);
  }
  p { margin: 0 0 3px; }
  p:last-child { margin-bottom: 0; }
</style>
