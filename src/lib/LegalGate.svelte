<script lang="ts">
  import LegalText from './LegalText.svelte';
  import { LEGAL_VERSION } from './legal';

  interface Props {
    onAccept: () => void;
    onDecline: () => void;
  }

  let { onAccept, onDecline }: Props = $props();
  let accepted = $state(false);
  let showFull = $state(false);
</script>

<div class="scrim" role="presentation"></div>

<div class="panel" role="dialog" aria-modal="true" aria-labelledby="legal-title">
  <header>
    <div id="legal-title" class="title">使用前请知悉</div>
    <div class="sub tiny muted">说明版本 {LEGAL_VERSION} · 仅首次或说明更新时出现</div>
  </header>

  <div class="body">
    <p class="lead">
      Orbclip 运行时只在本地工作：截图保存在你的电脑，<b>应用运行时不联网、不上传</b>。
    </p>
    <ul class="points">
      <li>请只截取你有权处理的内容；未经他人同意，不得截取、保存或传播其肖像、聊天记录、身份证件、金融/医疗/行踪等信息。</li>
      <li>不得用于偷拍、隐蔽监控、伪造证据、侵犯著作权、泄露商业秘密或国家秘密。</li>
      <li>截图可被编辑，马赛克不保证脱敏，截图不当然具备证据效力；拖入第三方 AI / 聊天 / 网盘后由该第三方处理。</li>
    </ul>

    <div class="facts">
      <span>截图仅保存在本机</span>
      <span>应用运行时无网络请求</span>
      <span>取消截图不落盘</span>
      <span>旧截图不自动删除</span>
    </div>

    <button class="link" onclick={() => (showFull = !showFull)}>
      {showFull ? '收起完整条款' : '查看完整条款'}
    </button>

    {#if showFull}
      <div class="full"><LegalText /></div>
    {/if}
  </div>

  <footer>
    <label class="ack">
      <input type="checkbox" bind:checked={accepted} />
      <span>我已阅读并知悉以上内容</span>
    </label>
    <div class="actions">
      <span class="tiny muted exit-hint">不使用将退出应用</span>
      <button class="ghost" onclick={onDecline}>退出</button>
      <button class="primary" disabled={!accepted} onclick={onAccept}>开始使用</button>
    </div>
  </footer>
</div>

<style>
  .scrim {
    position: fixed;
    inset: 0;
    z-index: 70;
    background: rgba(10, 24, 48, 0.32);
  }
  .panel {
    position: fixed;
    left: 50%;
    top: 50%;
    transform: translate(-50%, -50%);
    width: 420px;
    max-width: calc(100vw - 14px);
    max-height: min(466px, calc(100vh - 14px));
    border-radius: 18px;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    color: var(--ob-ink);
    z-index: 71;
    background: linear-gradient(160deg, #fdfeff 0%, #f0f7ff 62%, #e6f1ff 100%);
    box-shadow: 0 18px 48px rgba(24, 60, 120, 0.28);
  }
  header {
    flex: none;
    padding: 12px 16px 8px;
    border-bottom: 1px solid rgba(43, 124, 246, 0.16);
  }
  .title { font-size: 15px; font-weight: 700; }
  .sub { margin-top: 3px; }

  .body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 10px 16px;
  }
  .lead { margin: 0 0 7px; font-size: 12px; line-height: 1.5; }
  .lead b { color: var(--ob-blue-deep); }
  .points {
    margin: 0 0 8px;
    padding-left: 16px;
    font-size: 11px;
    line-height: 1.55;
    color: var(--ob-ink-soft);
  }
  .points li { margin-bottom: 3px; }
  .facts {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    margin: 0 0 8px;
  }
  .facts span {
    padding: 3px 7px;
    border-radius: 999px;
    font-size: 10px;
    font-weight: 600;
    color: var(--ob-blue-deep);
    background: rgba(43, 124, 246, 0.08);
    border: 1px solid rgba(43, 124, 246, 0.16);
  }
  .link {
    font-size: 11px;
    font-weight: 650;
    color: var(--ob-blue-deep);
    text-decoration: underline;
    padding: 2px 0;
  }
  .full {
    margin-top: 6px;
    padding: 7px 9px;
    border-radius: 9px;
    background: rgba(255, 255, 255, 0.68);
    border: 1px solid rgba(43, 124, 246, 0.16);
  }

  footer {
    flex: none;
    padding: 9px 16px 11px;
    border-top: 1px solid rgba(43, 124, 246, 0.16);
    background: rgba(255, 255, 255, 0.48);
  }
  .ack {
    display: flex;
    align-items: flex-start;
    gap: 7px;
    font-size: 11px;
    line-height: 1.45;
    cursor: pointer;
  }
  .ack input {
    accent-color: var(--ob-blue);
    width: 15px;
    height: 15px;
    flex: none;
    margin-top: 1px;
  }
  .actions {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 9px;
  }
  .exit-hint { margin-right: auto; }
  .ghost {
    padding: 6px 13px;
    border-radius: 9px;
    font-size: 12px;
    font-weight: 600;
    color: var(--ob-ink-soft);
    background: rgba(255, 255, 255, 0.7);
    border: 1px solid rgba(43, 124, 246, 0.22);
  }
  .ghost:hover { background: rgba(43, 124, 246, 0.08); }
  .primary {
    padding: 6px 15px;
    border-radius: 9px;
    font-size: 12px;
    font-weight: 650;
    color: #fff;
    background: linear-gradient(135deg, #4b93ff, #2b6fe4);
    box-shadow: 0 4px 12px rgba(43, 124, 246, 0.32);
  }
  .primary:hover { filter: brightness(1.08); }
  .primary:disabled { opacity: 0.45; cursor: not-allowed; filter: none; }
</style>
