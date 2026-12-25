<script lang="ts">
  interface Props {
    title: string;
    message: string;
    ack: string;
    confirmLabel: string;
    cancelLabel?: string;
    onConfirm: () => void;
    onCancel: () => void;
  }

  let {
    title,
    message,
    ack,
    confirmLabel,
    cancelLabel = '取消',
    onConfirm,
    onCancel
  }: Props = $props();

  let checked = $state(false);
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === 'Escape') onCancel();
  }}
/>

<div class="scrim" role="presentation" onclick={onCancel}></div>

<div class="panel" role="dialog" aria-modal="true" aria-labelledby="confirm-title">
  <h3 id="confirm-title">{title}</h3>
  <p class="msg">{message}</p>
  <label class="ack">
    <input type="checkbox" bind:checked={checked} />
    <span>{ack}</span>
  </label>
  <div class="actions">
    <button class="ghost" onclick={onCancel}>{cancelLabel}</button>
    <button class="primary" disabled={!checked} onclick={onConfirm}>{confirmLabel}</button>
  </div>
</div>

<style>
  .scrim {
    position: fixed;
    inset: 0;
    z-index: 80;
    background: rgba(10, 24, 48, 0.30);
  }
  .panel {
    position: fixed;
    left: 50%;
    top: 50%;
    transform: translate(-50%, -50%);
    width: 372px;
    max-width: calc(100vw - 18px);
    padding: 15px 17px 13px;
    border-radius: 16px;
    color: var(--ob-ink);
    z-index: 81;
    background: linear-gradient(160deg, #fdfeff 0%, #f0f7ff 65%, #e6f1ff 100%);
    box-shadow: 0 18px 48px rgba(24, 60, 120, 0.28);
  }
  h3 { margin: 0 0 7px; font-size: 14px; font-weight: 700; }
  .msg {
    margin: 0 0 10px;
    font-size: 11.5px;
    line-height: 1.55;
    color: var(--ob-ink-soft);
  }
  .ack {
    display: flex;
    align-items: flex-start;
    gap: 7px;
    padding: 7px 8px;
    border-radius: 8px;
    background: rgba(43, 124, 246, 0.07);
    border: 1px solid rgba(43, 124, 246, 0.14);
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
    justify-content: flex-end;
    gap: 8px;
    margin-top: 11px;
  }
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
