<script lang="ts">
  import Icon from './Icon.svelte';
  import { api, isTauri } from './ipc';
  import { getCurrentWindow, currentMonitor } from '@tauri-apps/api/window';
  import type { CaptureRecord, FlightItem } from './types';

  interface Props {
    recent: CaptureRecord[];
    thumbs: Record<string, string>;
    menuOpen: boolean;
    pinned: boolean;
    opacity: number;
    /** A just-finished file flying into the shelf. */
    flight?: FlightItem | null;
    /** Pin the big preview on this record (used for a freshly finished file). */
    autoPreviewId?: string;
    onFlightDone?: () => void;
    onOrbClick: () => void;
    onQuickCapture: () => void;
    onDragFile: (rec: CaptureRecord) => void;
    onPin: () => void;
    onSettings: () => void;
    onOpenDir: () => void;
    /** Reveal ONE capture in the OS file manager (right-click on a thumbnail). */
    onReveal: (path: string) => void;
    onHide: () => void;
    onSilent: () => void;
    onQuit: () => void;
    /** Grow the window before the right-click menu appears (idle window is tiny). */
    onContextOpen: () => void;
  }

  let {
    recent,
    thumbs,
    menuOpen,
    pinned,
    opacity,
    flight = null,
    autoPreviewId = '',
    onFlightDone,
    onOrbClick,
    onQuickCapture,
    onDragFile,
    onPin,
    onSettings,
    onOpenDir,
    onReveal,
    onHide,
    onSilent,
    onQuit,
    onContextOpen
  }: Props = $props();

  /** ONE fixed SQUARE board centred on the window. Both presets put the orb
   *  at the exact centre of the window (idle 120x120 anchor 60, menu 480x480
   *  anchor 240), so the ball NEVER jumps when the window resizes. */
  const W = 480;
  const H = 480;
  const CX = W / 2;
  const CY = H / 2;

  /* -------------------------------------------------------------------- fan
   * The library is a closed ring of 20 slots, but it is DRAWN as a fan: the
   * cards sit on an arc to the LEFT of the ball, each one tilted by its offset
   * so they spread out like a hand of cards. The slot in front of the ball
   * (arc centre, pointing straight left) is full size; slots towards either end
   * shrink, tilt further and fade. The ring wraps, so turning never hits an end.
   *
   * `pos` is a FLOAT index: 0 = newest screenshot at the arc centre, 1 = the one
   * before it. Rotation and snapping both drive this single number.
   */
  const FAN_R = 104; // arc radius — pulled in so the fan hugs the ball
  const FAN_MID = 180; // arc centre direction, screen coords (180° = straight left)
  const ARC_STEP = 22; // degrees between two neighbouring cards on the arc
  const ARC_MAX = 66; // visible half-span: |offset| <= 66° → 7 cards on screen
  const TILT = 0.42; // card tilt per degree of offset (same factor as the old fan)
  const CARD_W = 62;
  const CARD_H = 72;
  /** Smallest card, i.e. what the outermost thumbnails shrink to. */
  const SCALE_MIN = 0.52;

  /** Pointer-driven auto-scroll (replaces the old edge bands): hovering a
   *  card ABOVE or BELOW the front slot turns the ring on its own, and the
   *  speed grows with the pointer's angular distance from the centre.
   *  SPIN_DEAD covers the front slot AND its two direct neighbours, so
   *  resting on the centre card or the ones hugging it NEVER scrolls —
   *  no more accidental turns when aiming at the middle of the fan. */
  const SPIN_DEAD = 1.5; // slots: |offset| below this never turns
  const SPIN_MAX = 3.9; // slots: beyond the visible fan nothing turns
  const SPIN_GAIN = 0.7; // slots/second per slot of pointer offset

  /** Action icons hugging the RIGHT side of the orb, at 60% of the original
   *  scale and pulled closer in: a 120-degree arc leaves the bottom-right
   *  corner free for the magnified preview, so no icon is covered by it. */
  const RING_R = 52;
  const RING_FROM = -62;
  const RING_TO = 62;
  const RING_BTN = 23;

  type ActionKey = 'capture' | 'dir' | 'pin' | 'settings';
  const actions: { key: ActionKey; icon: string; title: string }[] = [
    { key: 'capture', icon: 'scissors', title: '区域截屏 · Alt+S' },
    { key: 'dir', icon: 'folder', title: '打开截图目录' },
    { key: 'pin', icon: 'pin', title: '保持菜单，可连续拖出' },
    { key: 'settings', icon: 'settings', title: '设置' }
  ];

  function runAction(key: ActionKey) {
    switch (key) {
      case 'capture': onQuickCapture(); break;
      case 'dir': onOpenDir(); break;
      case 'pin': onPin(); break;
      case 'settings': onSettings(); break;
    }
  }

  /** Position on an arc. `deg` uses screen coordinates (y grows downward). */
  function arcPos(deg: number, r: number) {
    const a = (deg * Math.PI) / 180;
    return { x: CX + r * Math.cos(a), y: CY + r * Math.sin(a) };
  }

  let contextOpen = $state(false);
  /** Per-thumbnail right-click menu: which capture, and where to draw it. */
  let cardMenu = $state<{ id: string; path: string; x: number; y: number } | null>(null);
  let hoverId = $state('');
  let activeId = $state('');
  let orbHovered = $state(false);

  /** Browser preview uses the same square board with a pale-blue backdrop. */
  let previewMode = !isTauri();

  /* ---------------------------- wheel state ---------------------------- */
  let count = $derived(recent.length);
  /** Continuous wheel position (0 = newest centred). */
  let pos = $state(0);
  /** Auto-scroll velocity in slots/second, signed. Positive = cards flow
   *  DOWNWARD (older captures take the front slot), negative = upward.
   *  Driven by where the pointer sits on the fan — see applySlots. */
  let spin = $state(0);
  let snapping = false;
  /** The stage element, needed to map pointer events into board coordinates. */
  let stageEl: HTMLElement | null = null;

  const wrap = (p: number): number => {
    const n = Math.max(1, count);
    return ((p % n) + n) % n;
  };

  /** Cards laid out along the fan arc. `off` is this card's angular distance
   *  from the arc centre; every visual property (tilt, size, fade) derives from
   *  it, so the fan stays consistent while the ring turns. */
  let wheel = $derived.by(() => {
    const n = count;
    if (!n) return [];
    return recent.map((rec, i) => {
      let d = i - pos;
      d = ((d % n) + n) % n;
      if (d > n / 2) d -= n;
      const off = d * ARC_STEP;
      const rad = ((FAN_MID + off) * Math.PI) / 180;
      const t = Math.min(1, Math.abs(off) / ARC_MAX);
      return {
        rec,
        index: i,
        off,
        // A hair wider than the visible span so cards ease out instead of
        // popping when they cross the end of the arc.
        visible: Math.abs(off) <= ARC_MAX + ARC_STEP * 0.6,
        x: CX + Math.cos(rad) * FAN_R,
        y: CY + Math.sin(rad) * FAN_R,
        rot: off * TILT,
        scale: SCALE_MIN + (1 - SCALE_MIN) * Math.pow(1 - t, 1.2),
        alpha: Math.min(1, Math.max(0.58, 1 - t * 0.42))
      };
    });
  });

  let ringItems = $derived.by(() => {
    const n = actions.length;
    const step = (RING_TO - RING_FROM) / (n - 1);
    return actions.map((a, i) => ({ ...a, pos: arcPos(RING_FROM + i * step, RING_R) }));
  });

  /** SVG path for the right-hand semiring (soft glass track behind the icons). */
  const ringPath = (() => {
    const p0 = arcPos(RING_FROM, RING_R);
    const p1 = arcPos(RING_TO, RING_R);
    return `M ${p0.x.toFixed(1)} ${p0.y.toFixed(1)} A ${RING_R} ${RING_R} 0 0 1 ${p1.x.toFixed(1)} ${p1.y.toFixed(1)}`;
  })();

  /** A finished file keeps its big preview pinned until the orb is clicked. */
  $effect(() => {
    if (autoPreviewId) {
      activeId = autoPreviewId;
      pos = 0;
    }
  });

  /* --------------------------- wheel animation --------------------------
   * One requestAnimationFrame loop for all motion, started lazily so an idle
   * orb costs nothing. `spin` is a continuous velocity in slots/second set by
   * the pointer's position on the fan; releasing eases to the nearest slot
   * (magnetic snap).
   */
  let raf = 0;
  let lastT = 0;

  function tick(t: number) {
    const dt = Math.min(64, t - lastT) / 1000;
    lastT = t;
    if (spin !== 0) {
      pos = wrap(pos + spin * dt);
    }
    if (snapping) {
      // `Math.round` is always within half a slot, so easing never takes the
      // long way round the ring — including across the 0/n seam.
      const target = Math.round(pos);
      const d = target - pos;
      if (Math.abs(d) < 0.004) {
        pos = wrap(target);
        snapping = false;
      } else {
        pos = wrap(pos + d * Math.min(1, dt * 14));
      }
    }
    if (spin !== 0 || snapping) {
      raf = requestAnimationFrame(tick);
    } else {
      raf = 0;
    }
  }

  function ensureLoop() {
    if (raf) return;
    lastT = performance.now();
    raf = requestAnimationFrame(tick);
  }

  /** Turn `slots` (pointer offset from the front slot, signed) into a scroll
   *  velocity. The front card and its two direct neighbours are dead; the
   *  further out the pointer sits, the faster the ring turns; past the
   *  visible fan nothing turns. Leaving the fan mid-turn eases to the nearest
   *  slot so a card always ends centred. */
  function applySlots(slots: number) {
    const a = Math.abs(slots);
    if (a < SPIN_DEAD || a > SPIN_MAX) {
      stopAuto();
      return;
    }
    // Upper cards (older captures) flow DOWN to the front: pointer above →
    // positive velocity → pos grows → the hovered card approaches the centre.
    spin = Math.sign(slots) * SPIN_GAIN * (a - SPIN_DEAD);
    snapping = false;
    ensureLoop();
  }

  function stopAuto() {
    if (spin === 0 && !snapping) return;
    spin = 0;
    snapping = true;
    ensureLoop();
  }

  /** Pointer moving over the board: recompute the velocity from raw geometry.
   *  Covers the gaps between cards; the cards themselves refresh the velocity
   *  via pointerenter while they flow beneath a STATIONARY pointer (hover
   *  boundary events fire when content moves, not only when the cursor does). */
  function onPointerTrack(e: PointerEvent) {
    if (!menuOpen || !count || !stageEl) return;
    const r = stageEl.getBoundingClientRect();
    if (!r.width) return;
    const x = e.clientX - r.left;
    const y = e.clientY - r.top;
    const dx = x - CX;
    const dy = y - CY;
    // Only the ring the cards actually sit on drives scrolling. This cleanly
    // ignores the orb (too close) and the magnify preview (too far).
    const dist = Math.hypot(dx, dy);
    if (dist < FAN_R - 46 || dist > FAN_R + 46) {
      stopAuto();
      return;
    }
    let off = (Math.atan2(dy, dx) * 180) / Math.PI - FAN_MID;
    off = (((off + 540) % 360) + 360) % 360 - 180;
    applySlots(off / ARC_STEP);
  }

  /** Bubbling pointerout: relatedTarget is null only when the pointer left
   *  the window entirely — a stationary pointer outside would otherwise keep
   *  the ring spinning forever. */
  function onStageOut(e: PointerEvent) {
    if (!e.relatedTarget) stopAuto();
  }

  /** Roll a specific slot to the front (click on a card). */
  function focusIndex(i: number) {
    const n = Math.max(1, count);
    let d = i - pos;
    d = ((d % n) + n) % n;
    if (d > n / 2) d -= n;
    if (Math.abs(d) < 0.01) return;
    pos = wrap(pos + d * 0.25);
    snapping = true;
    ensureLoop();
  }

  function onWheel(e: WheelEvent) {
    e.preventDefault();
    stopAuto();
    hoverId = '';
    pos = wrap(pos + (e.deltaY > 0 ? 0.6 : -0.6));
    snapping = true;
    ensureLoop();
  }

  /** The fan unmounts when the menu closes; a leftover velocity would keep
   *  the (invisible) ring turning, and a leftover zoom id would resurrect
   *  the HD overlay on the next open. */
  $effect(() => {
    if (!menuOpen) {
      stopAuto();
      zoomId = '';
    }
  });

  /* ------------------------------- drag gate ----------------------------
   * A plain CLICK must never start a native file drag. Until P0.9 the cards
   * called onDragFile straight from `pointerdown`, so every click-to-preview
   * also entered a modal OLE drag loop — the app looked frozen. Now the drag
   * only starts after the pointer really moves (>7px).
   */
  let dragGate: { rec: CaptureRecord; x: number; y: number; id: number } | null = null;

  function gateDragStart(e: PointerEvent, rec: CaptureRecord) {
    // A right-click opens the thumbnail menu; it must not arm a file drag.
    if (e.button !== 0) return;
    e.preventDefault();
    dragGate = { rec, x: e.screenX, y: e.screenY, id: e.pointerId };
    (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
  }

  function gateDragMove(e: PointerEvent) {
    const g = dragGate;
    if (!g || g.id !== e.pointerId) return;
    if (Math.hypot(e.screenX - g.x, e.screenY - g.y) < 7) return;
    dragGate = null;
    (e.currentTarget as HTMLElement).releasePointerCapture?.(e.pointerId);
    onDragFile(g.rec);
  }

  function gateDragEnd() {
    dragGate = null;
  }

  /* --------------------------- click-to-zoom ----------------------------
   * The SELECTED card, clicked AGAIN, opens a frameless HD preview. The
   * 256px thumb shows instantly and the full-resolution image swaps in as
   * soon as the backend decodes it. Any click (image, catcher, orb, Esc)
   * dismisses it; picking another card also closes it.
   */
  let zoomId = $state('');
  /** Decoded HD data URLs, cached per capture for the session. */
  let zoomHd = $state<Record<string, string>>({});
  let zoomRec = $derived(recent.find((r) => r.id === zoomId) ?? null);
  let zoomSrc = $derived(zoomId ? (zoomHd[zoomId] || thumbs[zoomId] || '') : '');

  /** Visible board rect in CSS px (stage coords), i.e. window ∩ monitor. The
   *  menu window DELIBERATELY hangs off-screen when the orb hugs an edge, so
   *  a naively centred 400px preview would be half off-screen — the exact
   *  "can't reach the right side" class of bug. The zoom fits inside the
   *  part of the board the user can actually see. */
  async function visibleBoardRect() {
    if (!isTauri()) return null;
    try {
      const win = getCurrentWindow();
      const [pos, size, mon, scale] = await Promise.all([
        win.outerPosition(),
        win.outerSize(),
        currentMonitor(),
        win.scaleFactor()
      ]);
      if (!mon) return null;
      const s = scale || 1;
      const x0 = Math.max(pos.x, mon.position.x);
      const x1 = Math.min(pos.x + size.width, mon.position.x + mon.size.width);
      const y0 = Math.max(pos.y, mon.position.y);
      const y1 = Math.min(pos.y + size.height, mon.position.y + mon.size.height);
      if (x1 <= x0 || y1 <= y0) return null;
      return {
        x0: (x0 - pos.x) / s,
        y0: (y0 - pos.y) / s,
        x1: (x1 - pos.x) / s,
        y1: (y1 - pos.y) / s
      };
    } catch {
      return null;
    }
  }

  const ZOOM_MAX = 400;
  let zoomBox = $state<{ x0: number; y0: number; x1: number; y1: number } | null>(null);

  /** Geometry for the zoom view: as large as 400px, but shrunk and re-centred
   *  to stay inside the visible board when the orb sits near a screen edge. */
  let zoomGeom = $derived.by(() => {
    const b = zoomBox;
    if (!b) return { w: ZOOM_MAX, h: ZOOM_MAX, cx: 240, cy: 240 };
    const w = Math.max(96, Math.min(ZOOM_MAX, b.x1 - b.x0 - 16));
    const h = Math.max(96, Math.min(ZOOM_MAX, b.y1 - b.y0 - 16));
    const cx = Math.min(
      Math.max((b.x0 + b.x1) / 2, b.x0 + w / 2 + 8),
      Math.max(b.x0 + 8, b.x1 - w / 2 - 8)
    );
    const cy = Math.min(
      Math.max((b.y0 + b.y1) / 2, b.y0 + h / 2 + 8),
      Math.max(b.y0 + 8, b.y1 - h / 2 - 8)
    );
    return { w, h, cx, cy };
  });

  function openZoom(rec: CaptureRecord) {
    // Measure FIRST so the view appears in its final place (no jump).
    visibleBoardRect().then((r) => {
      zoomBox = r;
      zoomId = rec.id;
    });
    if (!zoomHd[rec.id] && isTauri()) {
      api.loadFullImage(rec.path)
        .then((url) => {
          // Cache even if the user has moved on — one image, transient.
          zoomHd = { ...zoomHd, [rec.id]: url };
        })
        .catch(() => {}); // the thumb stays visible; HD is best-effort
    }
  }

  function closeZoom() {
    zoomId = '';
  }

  /* ------------------------- per-thumbnail menu -------------------------
   * Right-clicking a thumbnail must NOT open the orb menu (that one belongs to
   * the ball). It gets a one-item menu that reveals the file in Explorer.
   *
   * Cards deliberately carry NO `title`: the browser tooltip is a separate
   * window that pops up after a second of hovering, sits ON TOP of this menu
   * and swallows the click on「打开文件位置」(it also does not go away while the
   * pointer is still). The hover pop (2x) plus the「拖我到 Agent」badge carry
   * the hints instead.
   */
  const CARD_MENU_W = 138;
  const CARD_MENU_H = 34;

  function openCardMenu(rec: CaptureRecord, cx: number, cy: number, scale: number) {
    const half = (CARD_H / 2) * scale + 8;
    // Below the card by default; flip above when that would fall off the board.
    const below = cy + half;
    const y = below + CARD_MENU_H > H - 10 ? cy - half - CARD_MENU_H : below;
    cardMenu = {
      id: rec.id,
      path: rec.path,
      x: Math.min(W - CARD_MENU_W - 10, Math.max(10, cx - CARD_MENU_W / 2)),
      y: Math.max(10, Math.min(H - CARD_MENU_H - 10, y))
    };
    // Pin the big preview so it is obvious WHICH file the menu belongs to.
    activeId = rec.id;
  }

  function revealFromMenu() {
    const path = cardMenu?.path;
    cardMenu = null;
    if (path) onReveal(path);
  }

  /** --- Manual drag, replacing data-tauri-drag-region -------------------
   *  Tauri's drag region enters Windows' modal SC_MOVE loop, which paints an
   *  ugly black outline around transparent borderless windows. Moving the
   *  window with set_position() removes it. screenX/screenY are used because
   *  clientX/clientY stay (nearly) constant while the window follows the
   *  mouse, which would deadlock the drag. */
  let dragActive = $state(false);
  let dragMoved = $state(false);
  let dragOrigin: { x: number; y: number } | null = null;

  function orbPointerDown(e: PointerEvent) {
    if (e.button !== 0) return;
    dragActive = true;
    dragMoved = false;
    dragOrigin = { x: e.screenX, y: e.screenY };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    if (isTauri()) void api.beginOrbDrag().catch(() => {});
  }

  function orbPointerMove(e: PointerEvent) {
    if (!dragActive || !dragOrigin) return;
    const dx = e.screenX - dragOrigin.x;
    const dy = e.screenY - dragOrigin.y;
    if (!dragMoved && (Math.abs(dx) > 3 || Math.abs(dy) > 3)) dragMoved = true;
    if (dragMoved && isTauri()) void api.moveOrb(dx, dy).catch(() => {});
  }

  function orbPointerUp(e: PointerEvent) {
    if (!dragActive) return;
    dragActive = false;
    dragOrigin = null;
    try {
      (e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId);
    } catch {
      /* capture may already be gone after a window move */
    }
    if (isTauri()) void api.endOrbDrag().catch(() => {});
    // `click` fires right after pointerup: keep the flag long enough for the
    // click handler to suppress it, then reset on the next task.
    if (dragMoved) window.setTimeout(() => (dragMoved = false), 0);
  }

  /** The ONLY gesture that dismisses the file preview shelf. A drag of the orb
   *  must NOT be mistaken for a click (it also fires a click on release). */
  function orbClicked() {
    if (dragMoved) return;
    activeId = '';
    hoverId = '';
    contextOpen = false;
    onOrbClick();
  }

  function contextAction(fn: () => void) {
    contextOpen = false;
    fn();
  }

  function flightEnded(e: AnimationEvent) {
    if (e.target === e.currentTarget) onFlightDone?.();
  }
</script>

<svelte:window
  onclick={() => {
    contextOpen = false;
    cardMenu = null;
  }}
  onpointermove={onPointerTrack}
  onkeydown={(e) => {
    if (e.key === 'Escape') {
      closeZoom();
      cardMenu = null;
    }
  }}
/>

<div
  class="stage"
  class:preview={previewMode}
  class:flowing={spin !== 0}
  style="--cx: {CX}px; --cy: {CY}px; --orb-alpha: {opacity}"
  bind:this={stageEl}
  onpointerleave={() => (hoverId = '')}
  onpointerout={onStageOut}
  onwheel={menuOpen ? onWheel : undefined}
  role="presentation"
>
  {#if menuOpen}
    <!-- Right-hand half-ring of actions. -->
    <svg class="ring-track" width={W} height={H} viewBox="0 0 {W} {H}" aria-hidden="true">
      <path d={ringPath} class="ring-fill" />
      <path d={ringPath} class="ring-line" />
    </svg>

    {#each ringItems as item (item.key)}
      <button
        class="ring-btn"
        class:on={item.key === 'pin' && pinned}
        style="left:{item.pos.x - RING_BTN / 2}px; top:{item.pos.y - RING_BTN / 2}px"
        onclick={() => runAction(item.key)}
        title={item.title}
        aria-label={item.title}
      >
        <Icon name={item.icon} size={12} />
      </button>
    {/each}

    <!-- ===================== the screenshot fan ===================== -->
    {#if count}
      {#each wheel as item (item.rec.id)}
        {#if item.visible}
          <button
            class="thumb-card"
            class:active={activeId === item.rec.id}
            class:hovered={hoverId === item.rec.id}
            class:arriving={!!flight && flight.id === item.rec.id}
            style="left:{item.x - CARD_W / 2}px; top:{item.y - CARD_H / 2}px;
                   --s:{item.scale}; --a:{item.alpha}; --rot:{item.rot}deg;
                   z-index:{Math.round(item.scale * 100)}"
            onpointerenter={() => {
              hoverId = item.rec.id;
              // Entering a card parked away from the centre is itself the
              // scroll gesture; the flowing cards re-fire this as they pass,
              // so a STATIONARY pointer keeps the ring turning.
              applySlots(item.off / ARC_STEP);
            }}
            onclick={() => {
              if (activeId === item.rec.id) {
                // Already selected: the second click is the HD zoom toggle.
                openZoom(item.rec);
              } else {
                closeZoom();
                focusIndex(item.index);
                activeId = item.rec.id;
              }
            }}
            onpointerdown={(e) => gateDragStart(e, item.rec)}
            onpointermove={gateDragMove}
            onpointerup={gateDragEnd}
            onpointercancel={gateDragEnd}
            oncontextmenu={(e) => {
              e.preventDefault();
              e.stopPropagation();
              openCardMenu(item.rec, item.x, item.y, item.scale);
            }}
            aria-label="截图 {item.index + 1}，{item.rec.width}×{item.rec.height}"
          >
            {#if thumbs[item.rec.id]}
              <img src={thumbs[item.rec.id]} alt="截图缩略图" draggable="false" />
            {:else}
              <span class="thumb-empty"><Icon name="area" size={20} /></span>
            {/if}
            <span class="drag-flag"><Icon name="drag" size={10} /> 拖我到 Agent</span>
          </button>
        {/if}
      {/each}

      <!-- One-item menu for a right-clicked thumbnail. -->
      {#if cardMenu}
        <div
          class="card-menu"
          style="left:{cardMenu.x}px; top:{cardMenu.y}px"
          role="menu"
          tabindex="-1"
          onclick={(e) => e.stopPropagation()}
          onkeydown={(e) => e.stopPropagation()}
        >
          <button onclick={revealFromMenu}>
            <Icon name="folder" size={13} /> 打开文件位置
          </button>
        </div>
      {/if}
    {:else}
      <div class="empty-card">
        <Icon name="area" size={28} />
        <span class="cap-cn">暂无截图</span>
        <span class="cap-en">Alt+S to capture</span>
      </div>
    {/if}

    <!-- Finished file flies out of the orb and lands in the front slot. -->
    {#if flight && count}
      {@const f = flight}
      {@const fan0 = arcPos(FAN_MID, FAN_R)}
      {#key f.id}
        <div
          class="fly-ghost"
          style="left:{fan0.x - CARD_W / 2}px; top:{fan0.y - CARD_H / 2}px;
                 --from-x:{CX - fan0.x}px; --from-y:{CY - fan0.y}px"
          onanimationend={flightEnded}
          role="presentation"
        >
          {#if f.image}
            <img src={f.image} alt="刚刚完成的文件" draggable="false" />
          {/if}
          <span class="fly-ring"></span>
        </div>
      {/key}
    {/if}

    <!-- Click-to-zoom HD preview: the selected card clicked again. Frameless —
         just the screenshot floating over the desktop, filling most of the
         board. Any click (or Esc) dismisses it. -->
    {#if zoomRec}
      <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
      <!-- Esc (window handler) is the keyboard path for dismissing the zoom. -->
      <div class="zoom-catch" onclick={closeZoom} role="presentation"></div>
      <div
        class="zoom-view"
        style="left:{zoomGeom.cx}px; top:{zoomGeom.cy}px"
        onclick={closeZoom}
        role="presentation"
        aria-label="高清预览"
      >
        {#if zoomSrc}
          <img
            src={zoomSrc}
            alt="高清预览"
            draggable="false"
            style="max-width:{zoomGeom.w}px; max-height:{zoomGeom.h}px"
          />
        {:else}
          <span class="zoom-loading"><Icon name="area" size={24} /></span>
        {/if}
      </div>
    {/if}

    <!-- The finished file's landing spot doubles as its preview: hovering the
         front card pops it to twice its arc size, with the「拖我到 Agent」
         badge attached (no separate preview panel any more). -->
  {/if}

  <!-- The orb: white frosted disc + blue scissors, matching the reference artwork -->
  <button
    class="orb"
    class:expanded={menuOpen}
    class:dragging={dragActive && dragMoved}
    onpointerdown={orbPointerDown}
    onpointermove={orbPointerMove}
    onpointerup={orbPointerUp}
    onpointercancel={orbPointerUp}
    onpointerenter={() => (orbHovered = true)}
    onpointerleave={() => (orbHovered = false)}
    onclick={orbClicked}
    ondblclick={onQuickCapture}
    oncontextmenu={(e) => {
      e.preventDefault();
      onContextOpen();
      contextOpen = true;
    }}
    aria-label="Orbclip 悬浮球"
  >
    <span class="orb-shine"></span>
    <Icon name="scissors" size={menuOpen ? 24 : 22} />
  </button>

  <!-- The shortcut hint is HIDDEN by default and only pops up while the
       pointer touches the orb. No native `title` tooltip either. -->
  {#if orbHovered && !menuOpen}
    <div class="orb-tip glass"><Icon name="scissors" size={11} /> Alt+S 截屏</div>
  {/if}

  {#if contextOpen}
    <div
      class="ctx glass"
      role="menu"
      tabindex="-1"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => e.stopPropagation()}
    >
      <button onclick={() => contextAction(onQuickCapture)}>
        <Icon name="scissors" size={15} /> 区域截屏 <span>Alt+S</span>
      </button>
      <button onclick={() => contextAction(onOpenDir)}>
        <Icon name="folder" size={15} /> 打开截图目录
      </button>
      <button onclick={() => contextAction(onSettings)}>
        <Icon name="settings" size={15} /> 设置
      </button>
      <div class="sep"></div>
      <button onclick={() => contextAction(onHide)}>
        <Icon name="eye-off" size={15} /> 隐藏悬浮球 <span>Alt+O</span>
      </button>
      <button onclick={() => contextAction(onSilent)}>
        <Icon name="moon" size={15} /> 仅热键模式 <span>无托盘</span>
      </button>
      <button class="danger" onclick={() => contextAction(onQuit)}>
        <Icon name="power" size={15} /> 退出 Orbclip
      </button>
    </div>
  {/if}
</div>

<style>
  /* Fixed square board centred on the window. Idle (120x120) and menu
     (480x480) share it and BOTH anchor the orb at the board centre, so the
     physical ball never jumps. No border / outline here: a transparent
     borderless window must not paint a drag frame. */
  .stage {
    position: fixed;
    left: 50%; top: 50%;
    width: 480px; height: 480px;
    transform: translate(-50%, -50%);
    border: 0; outline: 0; box-shadow: none;
    pointer-events: none;
  }
  /* Browser-only preview board: mirrors the pale-blue reference artwork. */
  .stage.preview {
    border-radius: 28px;
    pointer-events: auto;
    background:
      radial-gradient(circle at 26% 18%, rgba(255,255,255,0.85), transparent 46%),
      linear-gradient(150deg, #eaf5ff 0%, #bcdcff 52%, #8fc2ff 100%);
    box-shadow: 0 26px 66px rgba(45,96,176,0.30), inset 0 1px 0 rgba(255,255,255,0.9);
    overflow: hidden;
  }
  .stage.preview::after {
    content: 'Orbclip · 浏览器预览（点击球体展开截图轮盘 + 右侧动作半圈）';
    position: absolute; left: 0; right: 0; bottom: 12px;
    text-align: center; font-size: 10px; font-weight: 600;
    color: rgba(31,45,77,0.55); pointer-events: none;
  }

  .orb {
    position: absolute;
    left: calc(var(--cx) - 28px);
    top: calc(var(--cy) - 28px);
    width: 56px;
    height: 56px;
    border-radius: 50%;
    pointer-events: auto;
    display: grid;
    place-items: center;
    overflow: hidden;
    outline: none !important;
    -webkit-tap-highlight-color: transparent;
    touch-action: none;
    color: var(--ob-blue);
    background:
      radial-gradient(circle at 30% 22%, rgba(255,255,255,0.98) 0%, rgba(255,255,255,0.42) 32%, transparent 62%),
      linear-gradient(150deg, rgba(255,255,255,0.94), rgba(214,234,255,0.88));
    border: 1px solid rgba(255,255,255,0.98);
    box-shadow:
      0 10px 26px rgba(45, 96, 176, 0.30),
      0 2px 7px rgba(45, 96, 176, 0.14),
      inset 0 1px 2px rgba(255,255,255,1),
      inset 0 -6px 14px rgba(120, 174, 240, 0.28);
    opacity: var(--orb-alpha);
    z-index: 40;
    transition: transform 180ms cubic-bezier(.2,.8,.2,1), box-shadow 180ms ease;
  }
  .orb:hover { transform: scale(1.10); }
  .orb.expanded {
    transform: scale(1.06);
    box-shadow: 0 0 0 5px rgba(255,255,255,0.20), 0 12px 32px rgba(45,96,176,0.34), inset 0 1px 2px #fff;
  }
  .orb.dragging { cursor: grabbing; transform: scale(1.04); }
  .orb:focus, .orb:focus-visible { outline: none !important; box-shadow: 0 10px 26px rgba(45,96,176,0.30); }
  .orb-shine {
    position: absolute; left: 9px; top: 6px;
    width: 24px; height: 13px; border-radius: 50%;
    background: linear-gradient(180deg, rgba(255,255,255,0.95), rgba(255,255,255,0));
    filter: blur(2px); pointer-events: none;
  }

  /* ---- inner half-ring of action icons (right of the orb) ---- */
  .ring-track {
    position: absolute; left: 0; top: 0;
    pointer-events: none; z-index: 10;
  }
  .ring-fill {
    fill: none;
    stroke: rgba(226, 240, 255, 0.55);
    stroke-width: 21;
    stroke-linecap: round;
  }
  .ring-line {
    fill: none;
    stroke: rgba(43, 124, 246, 0.28);
    stroke-width: 1.2;
    stroke-dasharray: 2 5;
  }
  .ring-btn {
    position: absolute;
    /* 23px = 60% of the previous 38px; keep in sync with RING_BTN. */
    width: 23px; height: 23px;
    border-radius: 50%;
    pointer-events: auto;
    display: grid; place-items: center;
    color: var(--ob-blue);
    background: linear-gradient(155deg, rgba(255,255,255,0.97), rgba(222,238,255,0.86));
    border: 1px solid rgba(255,255,255,0.98);
    box-shadow: 0 3px 8px rgba(45,96,176,0.24), inset 0 1px 0 #fff;
    backdrop-filter: blur(14px);
    -webkit-backdrop-filter: blur(14px);
    z-index: 22;
    transition: transform 160ms cubic-bezier(.16,.9,.24,1), box-shadow 160ms ease;
  }
  .ring-btn:hover {
    transform: scale(1.35);
    box-shadow: 0 8px 18px rgba(43,124,246,0.38), 0 0 0 2px rgba(43,124,246,0.42);
  }
  .ring-btn.on { background: linear-gradient(155deg, #d8e9ff, #b6d4ff); }

  /* ---- the fan ---- */
  /* No glass rail and no edge bands any more: the fan is just cards on an
     arc, and scrolling is driven by WHERE on the fan the pointer rests. */

  /* While the ring auto-scrolls, cards stream beneath a stationary pointer.
     Suppress the hover pop there, or every passing card flashes to 1.3x. */
  .stage.flowing .thumb-card:hover,
  .stage.flowing .thumb-card.hovered {
    transform: rotate(var(--rot)) scale(var(--s));
    box-shadow: 0 5px 14px rgba(31,45,77,0.26);
    opacity: var(--a);
  }

  /* ---- thumbnail right-click menu ---- */
  .card-menu {
    position: absolute;
    min-width: 138px;
    padding: 4px;
    border-radius: 10px;
    pointer-events: auto;
    z-index: 260;
    background: rgba(255,255,255,0.98);
    border: 1px solid rgba(255,255,255,1);
    box-shadow: 0 12px 28px rgba(45,96,176,0.30), 0 2px 6px rgba(45,96,176,0.16);
  }
  .card-menu button {
    display: flex; align-items: center; gap: 7px;
    width: 100%; padding: 7px 9px; border-radius: 7px;
    font-size: 11.5px; font-weight: 650; color: var(--ob-ink);
    text-align: left; white-space: nowrap;
  }
  .card-menu button:hover { background: rgba(43,124,246,0.12); color: var(--ob-blue-deep); }

  .thumb-card {
    position: absolute;
    width: 62px; height: 72px;
    padding: 3px;
    border-radius: 12px;
    pointer-events: auto;
    /* Pure white frame — no blue gradient tint and no backdrop blur. The
       screenshot must read as the screenshot, not as a tinted glass tile.
       overflow stays VISIBLE so the「拖我到 Agent」badge can hang just below
       the card instead of being clipped by it; the image clips itself via its
       own border-radius. */
    background: #fff;
    border: 1px solid rgba(255,255,255,0.96);
    box-shadow: 0 5px 14px rgba(31,45,77,0.26);
    opacity: var(--a);
    /* Tilt follows the card's position on the arc, so the stack opens like a
       hand of cards instead of a vertical list. */
    transform: rotate(var(--rot)) scale(var(--s));
    transform-origin: 50% 50%;
    /* No CSS transition on transform: the rAF loop already animates the ring
       one frame at a time. A transition here would fight it and lag. */
    transition: box-shadow 180ms ease, opacity 120ms ease;
  }
  .thumb-card img {
    width: 100%; height: 100%; object-fit: cover;
    border-radius: 9px; display: block;
  }
  .thumb-card:hover, .thumb-card.hovered {
    opacity: 1;
    /* Straighten and pop to 1.5x the arc size (+50%, halved from the original
       +100% which read as oversized). The lower bound keeps the outermost
       (0.52x) cards readable when touched. */
    transform: rotate(0deg) scale(max(calc(var(--s) * 1.5), 1.25));
    box-shadow: 0 16px 34px rgba(31,45,77,0.36);
    z-index: 200 !important;
  }
  .thumb-card.active {
    box-shadow: 0 0 0 2.5px var(--ob-blue), 0 12px 26px rgba(31,45,77,0.30);
  }
  .thumb-empty { display: grid; place-items: center; width: 100%; height: 100%; }

  /* ---- drag hint badge, hanging under the hovered / pinned card ---- */
  /* Replaces the「拖我到 Agent」corner of the removed preview panel. Hidden
     while the ring auto-scrolls, or every card streaming under a stationary
     pointer would flash the badge. */
  .drag-flag {
    position: absolute; left: 50%; bottom: -11px;
    transform: translateX(-50%);
    display: none;
    align-items: center; gap: 3px;
    padding: 2.5px 7px; border-radius: 999px; white-space: nowrap;
    font-size: 9px; font-weight: 650; color: #fff;
    background: rgba(27,95,208,0.86);
    box-shadow: 0 2px 8px rgba(27,95,208,0.4);
    pointer-events: none;
    z-index: 210;
  }
  .thumb-card:hover .drag-flag,
  .thumb-card.hovered .drag-flag,
  .thumb-card.active .drag-flag { display: flex; }
  .stage.flowing .drag-flag { display: none !important; }

  .thumb-empty { display: grid; place-items: center; width: 100%; height: 100%; }

  /* ---- click-to-zoom HD preview ---- */
  /* Frameless by design: no card, no border, no caption — the screenshot
     itself. Size and centre come from zoomGeom, which fits the VISIBLE part
     of the board (window ∩ monitor), so an orb hugging the right screen edge
     still gets a fully on-screen preview instead of a half-clipped one. */
  .zoom-catch {
    position: absolute; inset: 0;
    pointer-events: auto;
    z-index: 240;
  }
  .zoom-view {
    position: absolute;
    transform: translate(-50%, -50%);
    display: grid; place-items: center;
    pointer-events: auto;
    cursor: zoom-out;
    z-index: 245;
    animation: zoom-in 170ms cubic-bezier(.2,.8,.2,1);
    box-shadow: 0 22px 56px rgba(31,45,77,0.42);
    border-radius: 10px;
    /* Transparent padding so the soft shadow reads around the image without
       painting a visible frame. */
    padding: 6px;
  }
  .zoom-view img {
    object-fit: contain; display: block;
    border-radius: 8px;
  }
  .zoom-loading {
    width: 64px; height: 64px; display: grid; place-items: center;
    border-radius: 10px;
    color: rgba(43,124,246,0.72);
    background: rgba(255,255,255,0.92);
    animation: zoom-pulse 1s ease-in-out infinite;
  }
  @keyframes zoom-in {
    from { transform: translate(-50%, -50%) scale(0.82); opacity: 0; }
  }
  @keyframes zoom-pulse { 50% { opacity: 0.35; } }

  .empty-card {
    position: absolute;
    left: 38px; top: 196px;
    width: 124px; height: 96px; border-radius: 18px;
    display: grid; place-items: center; align-content: center; gap: 2px;
    background: #fff;
    border: 1px solid rgba(43,124,246,0.14);
    box-shadow: 0 10px 26px rgba(31,45,77,0.22);
    pointer-events: none; color: var(--ob-blue);
  }

  /* ---- fly-in: the finished file leaves the orb and lands on the fan ---- */
  .fly-ghost {
    position: absolute;
    width: 62px; height: 72px;
    padding: 3px;
    border-radius: 12px;
    background: #fff;
    border: 1px solid #fff;
    box-shadow: 0 18px 44px rgba(31,45,77,0.42);
    z-index: 35;
    pointer-events: none;
    animation: fly-in 780ms cubic-bezier(.18,.86,.24,1) forwards;
  }
  .fly-ghost img { width: 100%; height: 100%; object-fit: cover; border-radius: 8px; display: block; }
  .fly-ring {
    position: absolute; inset: -6px; border-radius: 18px;
    border: 2px solid rgba(43,124,246,0.55);
    animation: ring-pulse 780ms ease-out forwards;
  }
  @keyframes fly-in {
    0%   { transform: translate(var(--from-x), var(--from-y)) scale(2.2) rotate(-14deg); opacity: 0; filter: blur(3px); }
    16%  { opacity: 1; filter: blur(0); }
    72%  { opacity: 1; }
    100% { transform: translate(0, 0) scale(1) rotate(0deg); opacity: 0; }
  }
  @keyframes ring-pulse {
    0%   { transform: scale(.7); opacity: .9; }
    100% { transform: scale(1.9); opacity: 0; }
  }
  .thumb-card.arriving { animation: card-land 440ms 540ms both; }
  @keyframes card-land {
    0%   { transform: scale(calc(var(--s) * .4)); opacity: 0; }
    70%  { transform: scale(calc(var(--s) * 1.14)); opacity: 1; }
    100% { transform: scale(var(--s)); opacity: var(--a); }
  }

  /* ---- hover-only shortcut hint (idle state) ---- */
  .orb-tip {
    position: absolute;
    left: var(--cx); top: calc(var(--cy) + 34px);
    transform: translateX(-50%);
    display: flex; align-items: center; gap: 4px;
    white-space: nowrap; font-size: 9px; font-weight: 650;
    padding: 3px 9px; border-radius: 999px;
    color: var(--ob-ink); pointer-events: none; z-index: 46;
  }

  /* ---- context menu ---- */
  .ctx {
    position: absolute;
    left: calc(var(--cx) + 34px); top: calc(var(--cy) - 116px);
    width: 200px; padding: 6px; border-radius: 14px;
    pointer-events: auto;
    z-index: 45;
  }
  .ctx button {
    display: flex; align-items: center; gap: 8px;
    width: 100%; padding: 7px 9px; border-radius: 9px;
    font-size: 12px; text-align: left; color: var(--ob-ink);
  }
  .ctx button:hover { background: rgba(43,124,246,0.12); }
  .ctx button span { margin-left: auto; color: var(--ob-ink-soft); font-size: 10px; }
  .ctx .danger { color: #d93a32; }
  .sep { height: 1px; margin: 5px 4px; background: rgba(43,124,246,0.18); }
</style>
