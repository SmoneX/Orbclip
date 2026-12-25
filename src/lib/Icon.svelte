<script lang="ts">
  /**
   * Icon set for a screenshot-only app:
   *   scissors / area / brush / frame / text / pixelate / ellipse / arrow
   * plus the editor, wheel and menu actions. Blue line work, everything is
   * inline SVG - no icon font, no external assets, no licence risk.
   */
  interface Props {
    name: string;
    size?: number;
  }
  let { name, size = 20 }: Props = $props();

  const blue = '#2b7cf6';
  const deep = '#1b5fd0';
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  aria-hidden="true"
  focusable="false"
>
  {#if name === 'scissors' || name === 'capture'}
    <!-- capture: scissors -->
    <circle cx="6.4" cy="17.8" r="2.5" stroke={blue} stroke-width="1.7" />
    <circle cx="17.6" cy="17.8" r="2.5" stroke={blue} stroke-width="1.7" />
    <path d="M8.3 16.1 18.2 4.6M15.7 16.1 5.8 4.6" stroke={blue} stroke-width="1.7" stroke-linecap="round" />
    <circle cx="12" cy="10.3" r="1" fill={deep} />
  {:else if name === 'moon'}
    <!-- 仅热键模式: the app goes dark and quiet -->
    <path d="M20 14.4A8.4 8.4 0 0 1 9.6 4a8.5 8.5 0 1 0 10.4 10.4Z" fill="rgba(43,124,246,0.16)" stroke={blue} stroke-width="1.7" stroke-linejoin="round" />
  {:else if name === 'chevron'}
    <path d="M6.5 14.5 12 9l5.5 5.5" stroke={blue} stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round" />
  {:else if name === 'area'}
    <rect x="4.2" y="4.2" width="15.6" height="15.6" rx="3.2" stroke={blue} stroke-width="1.8" stroke-dasharray="3 2.6" stroke-linecap="round" />
    <path d="M12 3v2.4M12 18.6V21M3 12h2.4M18.6 12H21" stroke={blue} stroke-width="1.5" stroke-linecap="round" />
  {:else if name === 'brush' || name === 'pen'}
    <path d="M14.2 4.6a2.1 2.1 0 0 1 3 3L9.6 15.2l-3.8 1 1-3.8 7.4-7.8Z" fill="rgba(43,124,246,0.16)" stroke={blue} stroke-width="1.6" stroke-linejoin="round" />
    <path d="m13.4 6.6 3.2 3.2" stroke={deep} stroke-width="1.5" stroke-linecap="round" />
    <path d="M6.1 16.8c-.9.5-1.5 1.6-1.6 2.9 1.3-.1 2.4-.7 2.9-1.6" fill={blue} stroke={deep} stroke-width="1.2" stroke-linejoin="round" />
  {:else if name === 'frame' || name === 'rect'}
    <rect x="4" y="4" width="16" height="16" rx="2.6" stroke={blue} stroke-width="1.8" />
    <rect x="7.2" y="7.2" width="9.6" height="9.6" rx="1.2" stroke={blue} stroke-width="1.3" opacity="0.62" />
  {:else if name === 'text'}
    <rect x="3.5" y="3.5" width="17" height="17" rx="4.6" fill={blue} />
    <path d="M8 8.4h8M12 8.4v8" stroke="#fff" stroke-width="2.1" stroke-linecap="round" />
  {:else if name === 'pixelate' || name === 'mask'}
    <rect x="4" y="4" width="16" height="16" rx="3.2" stroke={blue} stroke-width="1.4" />
    <path d="M4 10h5v5H4zM14.5 4h5.5v5.5h-5.5z" fill={blue} opacity="0.85" />
    <path d="M9 15h5.5v5H9z" fill={blue} opacity="0.52" />
    <path d="M14.5 9.5h5.5V15h-5.5z" fill={blue} opacity="0.3" />
  {:else if name === 'ellipse'}
    <ellipse cx="12" cy="12" rx="9" ry="6.6" stroke={blue} stroke-width="1.8" />
    <ellipse cx="12" cy="12" rx="6.4" ry="4.2" stroke={blue} stroke-width="1.1" opacity="0.45" />
  {:else if name === 'arrow'}
    <path d="M4.5 19 18.5 5.4" stroke={blue} stroke-width="2" stroke-linecap="round" />
    <path d="M11.4 5.2h7.4v7.4" stroke={blue} stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
  {:else if name === 'undo'}
    <path d="M8.4 7.4 4.6 11l3.8 3.6" stroke={blue} stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" />
    <path d="M4.6 11h9.1a5.1 5.1 0 0 1 0 10.2H9.8" stroke={blue} stroke-width="1.9" stroke-linecap="round" />
  {:else if name === 'clear'}
    <path d="M5 7.5h14M9 7.5V5.4h6v2.1M7 7.5l.8 12h8.4l.8-12" stroke={blue} stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" />
  {:else if name === 'check'}
    <path d="m4.8 12.6 4.6 4.6L19.4 7.2" stroke={blue} stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" />
  {:else if name === 'close'}
    <path d="M6.5 6.5l11 11M17.5 6.5l-11 11" stroke={blue} stroke-width="2" stroke-linecap="round" />
  {:else if name === 'pin'}
    <path d="M9 3.6h6l-.7 5.1 3.1 3.1v2H6.6v-2l3.1-3.1L9 3.6Z" fill="rgba(43,124,246,0.16)" stroke={blue} stroke-width="1.6" stroke-linejoin="round" />
    <path d="M12 13.8V21" stroke={blue} stroke-width="1.7" stroke-linecap="round" />
  {:else if name === 'folder'}
    <path d="M3.5 7.2a2 2 0 0 1 2-2h3.7l2 2.3h7.3a2 2 0 0 1 2 2v8.3a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2V7.2Z" fill="rgba(43,124,246,0.14)" stroke={blue} stroke-width="1.6" stroke-linejoin="round" />
  {:else if name === 'settings'}
    <circle cx="12" cy="12" r="3.1" stroke={blue} stroke-width="1.7" />
    <path d="M12 3.2v2.2M12 18.6v2.2M3.2 12h2.2M18.6 12h2.2M5.8 5.8l1.6 1.6M16.6 16.6l1.6 1.6M18.2 5.8l-1.6 1.6M7.4 16.6l-1.6 1.6" stroke={blue} stroke-width="1.7" stroke-linecap="round" />
  {:else if name === 'eye-off'}
    <path d="M3 12s3.6-5.4 9-5.4c1.3 0 2.5.3 3.6.8M21 12s-3.6 5.4-9 5.4c-1.3 0-2.5-.3-3.6-.8" stroke={blue} stroke-width="1.7" stroke-linecap="round" />
    <path d="M4 4l16 16" stroke={blue} stroke-width="1.8" stroke-linecap="round" />
  {:else if name === 'power'}
    <path d="M12 3.4v7.2" stroke={blue} stroke-width="2" stroke-linecap="round" />
    <path d="M6.6 6.9a7.4 7.4 0 1 0 10.8 0" stroke={blue} stroke-width="2" stroke-linecap="round" />
  {:else if name === 'drag'}
    <path d="M9 5.5h.01M15 5.5h.01M9 12h.01M15 12h.01M9 18.5h.01M15 18.5h.01" stroke={blue} stroke-width="2.6" stroke-linecap="round" />
  {/if}
</svg>

<style>
  svg { display: block; flex: none; }
</style>
