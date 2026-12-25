<script lang="ts">
  import { tick } from 'svelte';
  import Icon from './Icon.svelte';
  import { api } from './ipc';
  import type { CaptureSource, GrabResult, Point, Region, Shape, Tool } from './types';

  interface Props {
    onCancel: () => void;
    onCommit: (
      pngDataUrl: string,
      width: number,
      height: number,
      region: Region,
      scaleFactor: number,
      source: CaptureSource
    ) => void;
    onToast: (message: string) => void;
    /** Bounds (overlay CSS px) of the active window detected at capture start.
     *  Click inside or press Enter to capture it whole; dragging still selects
     *  a free region. */
    windowHint?: Region | null;
  }

  let { onCancel, onCommit, onToast, windowHint = null }: Props = $props();

  let phase = $state<'select' | 'edit'>('select');
  let start = $state<Point>({ x: 0, y: 0 });
  let current = $state<Point>({ x: 0, y: 0 });
  let dragging = $state(false);
  let rect = $state<Region>({ x: 0, y: 0, width: 0, height: 0 });
  let captureSource = $state<CaptureSource>('region');
  let grab = $state<GrabResult | null>(null);
  let busy = $state(false);

  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let textInputEl = $state<HTMLInputElement | null>(null);
  let baseImage: HTMLImageElement | null = null;
  /** Pristine screenshot layer. Mosaics sample THIS, never the live canvas,
   *  so re-pixelating on every redraw cannot compound into a grey blob. */
  let baseLayer: HTMLCanvasElement | null = null;

  let tool = $state<Tool>('pen');
  let color = $state('#ff5f57');
  let lineWidth = $state(3);
  let shapes = $state<Shape[]>([]);
  let draft = $state<Shape | null>(null);
  let drawing = $state(false);

  let textEditing = $state(false);
  let textValue = $state('');
  let textPos = $state<Point>({ x: 0, y: 0 });
  let textClient = $state<Point>({ x: 0, y: 0 });

  /** P0.4: a text whose CONTENT is confirmed but whose POSITION is still
   *  adjustable. The user can drag it anywhere, then click away / press Enter
   *  to drop it, or Esc to discard. It is drawn with a dashed handle box. */
  let pendingText = $state<Shape | null>(null);
  let textDragging = $state(false);
  let textDragOffset = $state<Point>({ x: 0, y: 0 });

  const colors = ['#ff5f57', '#febc2e', '#28c840', '#2b7cf6', '#8b5cf6', '#1f2d4d'];
  const tools: { key: Tool; icon: string; label: string; hint: string }[] = [
    { key: 'pen', icon: 'brush', label: '画笔', hint: '画笔 Brush' },
    { key: 'rect', icon: 'frame', label: '边框', hint: '边框 Frame' },
    { key: 'ellipse', icon: 'ellipse', label: '画圈', hint: '画圈 Ellipse' },
    { key: 'arrow', icon: 'arrow', label: '箭头', hint: '箭头 Arrow' },
    { key: 'text', icon: 'text', label: '文字', hint: '文字 Text' },
    { key: 'mask', icon: 'pixelate', label: '马赛克', hint: '马赛克 Pixelate（线宽=颗粒大小）' }
  ];

  let selRect = $derived.by(() => {
    const x = Math.min(start.x, current.x);
    const y = Math.min(start.y, current.y);
    return {
      x,
      y,
      width: Math.abs(current.x - start.x),
      height: Math.abs(current.y - start.y)
    };
  });
  /** A press only becomes a free-region drag after the pointer moves a few px,
   *  so a plain click can select the highlighted active window instead. */
  const dragMoved = $derived(
    dragging && (Math.abs(current.x - start.x) > 4 || Math.abs(current.y - start.y) > 4)
  );

  function beginSelect(e: PointerEvent) {
    if (phase !== 'select' || busy) return;
    dragging = true;
    start = { x: e.clientX, y: e.clientY };
    current = { x: e.clientX, y: e.clientY };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }

  function moveSelect(e: PointerEvent) {
    if (!dragging) return;
    current = { x: e.clientX, y: e.clientY };
  }

  async function endSelect() {
    if (!dragging) return;
    // Read the raw coordinates BEFORE clearing `dragging`: the derived
    // `dragMoved` flips to false together with `dragging`.
    const moved =
      Math.abs(current.x - start.x) > 4 || Math.abs(current.y - start.y) > 4;
    dragging = false;
    if (!moved) {
      if (windowHint && pointInHint(start.x, start.y)) {
        await captureRegion(windowHint, 'window');
      }
      return;
    }
    const r = selRect;
    if (r.width < 8 || r.height < 8) return;
    await captureRegion(r, 'region');
  }

  function pointInHint(x: number, y: number): boolean {
    if (!windowHint) return false;
    return (
      x >= windowHint.x &&
      x <= windowHint.x + windowHint.width &&
      y >= windowHint.y &&
      y <= windowHint.y + windowHint.height
    );
  }

  async function captureRegion(r: Region, source: CaptureSource) {
    if (busy) return;
    rect = r;
    captureSource = source;
    busy = true;
    try {
      const result = await api.grabRegion({
        x: r.x,
        y: r.y,
        width: r.width,
        height: r.height
      });
      grab = result;
      phase = 'edit';
      await tick();
      setupCanvas(result);
      // The transparent topmost window can be visible without owning OS
      // keyboard focus. Re-assert it before the annotation editor needs keys.
      void api.focusWindow().catch(() => {});
    } catch (err) {
      onToast(`截图失败：${String(err)}`);
      onCancel();
    } finally {
      busy = false;
    }
  }

  function setupCanvas(result: GrabResult) {
    const el = canvasEl;
    if (!el) return;
    el.width = result.width;
    el.height = result.height;
    const img = new Image();
    img.onload = () => {
      baseImage = img;
      const layer = document.createElement('canvas');
      layer.width = result.width;
      layer.height = result.height;
      layer.getContext('2d')?.drawImage(img, 0, 0);
      baseLayer = layer;
      redraw();
    };
    img.src = 'data:image/png;base64,' + result.pngBase64;
  }

  /** Traditional block mosaic: average each cell by downsampling the pristine
   *  screenshot, then blow it back up with smoothing disabled (hard squares).
   *  `shape.width` (the chosen line width, DPI-scaled) sets the grain size. */
  function applyMosaic(ctx: CanvasRenderingContext2D, s: Shape) {
    const src = baseLayer;
    if (!src) return;
    const x0 = Math.max(0, Math.floor(Math.min(s.from.x, s.to.x)));
    const y0 = Math.max(0, Math.floor(Math.min(s.from.y, s.to.y)));
    const x1 = Math.min(src.width, Math.ceil(Math.max(s.from.x, s.to.x)));
    const y1 = Math.min(src.height, Math.ceil(Math.max(s.from.y, s.to.y)));
    const rw = x1 - x0;
    const rh = y1 - y0;
    if (rw < 2 || rh < 2) return;

    const block = Math.max(6, Math.round(s.width * 2.6));
    const sw = Math.max(1, Math.ceil(rw / block));
    const sh = Math.max(1, Math.ceil(rh / block));
    const tmp = document.createElement('canvas');
    tmp.width = sw;
    tmp.height = sh;
    const tctx = tmp.getContext('2d');
    if (!tctx) return;
    tctx.imageSmoothingEnabled = true;
    tctx.imageSmoothingQuality = 'high';
    tctx.drawImage(src, x0, y0, rw, rh, 0, 0, sw, sh);

    ctx.save();
    ctx.imageSmoothingEnabled = false;
    ctx.drawImage(tmp, 0, 0, sw, sh, x0, y0, rw, rh);
    ctx.restore();
  }

  function drawShape(ctx: CanvasRenderingContext2D, s: Shape) {
    ctx.save();
    ctx.strokeStyle = s.color;
    ctx.fillStyle = s.color;
    ctx.lineWidth = s.width;
    ctx.lineCap = 'round';
    ctx.lineJoin = 'round';
    const { x: x1, y: y1 } = s.from;
    const { x: x2, y: y2 } = s.to;
    const x = Math.min(x1, x2);
    const y = Math.min(y1, y2);
    const w = Math.abs(x2 - x1);
    const h = Math.abs(y2 - y1);

    switch (s.tool) {
      case 'pen': {
        ctx.beginPath();
        const pts = s.points ?? [s.from, s.to];
        if (pts.length) {
          ctx.moveTo(pts[0].x, pts[0].y);
          for (let i = 1; i < pts.length; i++) ctx.lineTo(pts[i].x, pts[i].y);
        }
        ctx.stroke();
        break;
      }
      case 'rect':
        ctx.strokeRect(x, y, w, h);
        break;
      case 'ellipse':
        ctx.beginPath();
        ctx.ellipse(x + w / 2, y + h / 2, Math.max(w / 2, 1), Math.max(h / 2, 1), 0, 0, Math.PI * 2);
        ctx.stroke();
        break;
      case 'arrow': {
        ctx.beginPath();
        ctx.moveTo(x1, y1);
        ctx.lineTo(x2, y2);
        ctx.stroke();
        const angle = Math.atan2(y2 - y1, x2 - x1);
        const head = Math.max(12, s.width * 5);
        ctx.beginPath();
        ctx.moveTo(x2, y2);
        ctx.lineTo(x2 - head * Math.cos(angle - 0.5), y2 - head * Math.sin(angle - 0.5));
        ctx.lineTo(x2 - head * Math.cos(angle + 0.5), y2 - head * Math.sin(angle + 0.5));
        ctx.closePath();
        ctx.fill();
        break;
      }
      case 'text':
        ctx.font = `600 ${Math.max(15, s.width * 7)}px system-ui, sans-serif`;
        ctx.shadowColor = 'rgba(0,0,0,0.55)';
        ctx.shadowBlur = 4;
        ctx.fillText(s.text ?? '', x1, y1);
        break;
    }
    ctx.restore();
  }

  function redraw() {
    const el = canvasEl;
    if (!el) return;
    const ctx = el.getContext('2d');
    if (!ctx) return;
    ctx.clearRect(0, 0, el.width, el.height);
    if (baseImage) ctx.drawImage(baseImage, 0, 0, el.width, el.height);
    // Mosaics go down FIRST so pen/frame/text stay legible on top of them,
    // and so their source is always the pristine screenshot.
    for (const s of shapes) if (s.tool === 'mask') applyMosaic(ctx, s);
    for (const s of shapes) if (s.tool !== 'mask') drawShape(ctx, s);
    if (draft?.tool === 'mask') applyMosaic(ctx, draft);
    if (draft && draft.tool !== 'mask') drawShape(ctx, draft);
    // Live preview of the text currently being typed, so there is always
    // visible feedback even if the floating input steals/loses focus.
    if (textEditing && textValue) {
      drawShape(ctx, {
        tool: 'text',
        color,
        width: lineWidth * (grab?.scaleFactor ?? 1),
        from: textPos,
        to: textPos,
        text: textValue
      });
    }
    // P0.4: confirmed-but-movable text is drawn on top with a dashed handle
    // box so the user can SEE that it is draggable before placing it.
    if (pendingText) {
      drawShape(ctx, pendingText);
      const b = pendingBox();
      if (b) {
        const lw = Math.max(1.5, (grab?.scaleFactor ?? 1) * 1.5);
        ctx.save();
        ctx.strokeStyle = '#2b7cf6';
        ctx.lineWidth = lw;
        ctx.setLineDash([6 * lw, 4 * lw]);
        ctx.strokeRect(b.x, b.y, b.w, b.h);
        ctx.setLineDash([]);
        ctx.fillStyle = '#ffffff';
        for (const [hx, hy] of [
          [b.x, b.y],
          [b.x + b.w, b.y],
          [b.x, b.y + b.h],
          [b.x + b.w, b.y + b.h]
        ]) {
          ctx.beginPath();
          ctx.rect(hx - 3 * lw, hy - 3 * lw, 6 * lw, 6 * lw);
          ctx.fill();
          ctx.stroke();
        }
        ctx.restore();
      }
    }
  }

  /** Bounding box of the pending text in CANVAS pixels, padded so the grab
   *  target is comfortably larger than the glyphs. */
  function pendingBox(): { x: number; y: number; w: number; h: number } | null {
    const el = canvasEl;
    const s = pendingText;
    if (!el || !s) return null;
    const ctx = el.getContext('2d');
    if (!ctx) return null;
    const fs = Math.max(15, s.width * 7);
    ctx.font = `600 ${fs}px system-ui, sans-serif`;
    const w = ctx.measureText(s.text ?? '').width;
    return {
      x: s.from.x - 8,
      y: s.from.y - fs - 6,
      w: Math.max(w, 18) + 16,
      h: fs + 14
    };
  }

  /** Drop the movable text into the committed shape list. */
  function finalizePending() {
    if (!pendingText) return;
    shapes.push(pendingText);
    pendingText = null;
    textDragging = false;
    redraw();
  }

  function discardPending() {
    pendingText = null;
    textDragging = false;
    redraw();
  }

  /** Any action that leaves the "place text" state must settle it first. */
  function settleText() {
    commitText();
    finalizePending();
  }

  function toCanvas(e: PointerEvent): Point {
    const el = canvasEl;
    if (!el) return { x: 0, y: 0 };
    const r = el.getBoundingClientRect();
    return {
      x: (e.clientX - r.left) * (el.width / Math.max(r.width, 1)),
      y: (e.clientY - r.top) * (el.height / Math.max(r.height, 1))
    };
  }

  function beginDraw(e: PointerEvent) {
    if (phase !== 'edit') return;
    const p = toCanvas(e);

    // P0.4: if a confirmed text is still movable, dragging inside its handle
    // box moves it; clicking OUTSIDE drops it in place and proceeds normally.
    if (pendingText) {
      const b = pendingBox();
      if (b && p.x >= b.x && p.x <= b.x + b.w && p.y >= b.y && p.y <= b.y + b.h) {
        e.preventDefault();
        e.stopPropagation();
        textDragging = true;
        textDragOffset = { x: p.x - pendingText.from.x, y: p.y - pendingText.from.y };
        canvasEl?.setPointerCapture(e.pointerId);
        return;
      }
      finalizePending();
    }

    if (tool === 'text') {
      // Without preventDefault the browser moves focus to <body> right after
      // pointerdown, which instantly blurs (and destroys) the new input.
      e.preventDefault();
      e.stopPropagation();
      textPos = p;
      // Clamp the floating input so it is never clipped by the window edge.
      const maxX = Math.max(8, window.innerWidth - 190);
      const maxY = Math.max(8, window.innerHeight - 46);
      textClient = {
        x: Math.min(Math.max(8, e.clientX), maxX),
        y: Math.min(Math.max(8, e.clientY), maxY)
      };
      textValue = '';
      textEditing = true;
      void api.focusWindow().catch(() => {});
      tick().then(() => {
        textInputEl?.focus({ preventScroll: true });
        // Second attempt: WebView2 may apply the pointerdown focus change a
        // frame later, so re-focus once the native event loop has settled.
        window.setTimeout(() => textInputEl?.focus({ preventScroll: true }), 40);
      });
      return;
    }
    drawing = true;
    const scale = grab?.scaleFactor ?? 1;
    draft = {
      tool,
      color,
      width: lineWidth * scale,
      from: p,
      to: p,
      points: tool === 'pen' ? [p] : undefined
    };
    canvasEl?.setPointerCapture(e.pointerId);
    redraw();
  }

  function moveDraw(e: PointerEvent) {
    if (textDragging && pendingText) {
      const p = toCanvas(e);
      const at = { x: p.x - textDragOffset.x, y: p.y - textDragOffset.y };
      pendingText = { ...pendingText, from: at, to: at };
      redraw();
      return;
    }
    if (!drawing || !draft) return;
    const p = toCanvas(e);
    draft = {
      ...draft,
      to: p,
      points: draft.tool === 'pen' ? [...(draft.points ?? []), p] : undefined
    };
    redraw();
  }

  function endDraw() {
    if (textDragging) {
      // Keep the text movable: the user may drag it again before placing it.
      textDragging = false;
      redraw();
      return;
    }
    if (!drawing || !draft) return;
    drawing = false;
    shapes.push(draft);
    draft = null;
    redraw();
  }

  /** Enter in the text input confirms the CONTENT and turns the label into a
   *  movable object (it is no longer stamped immediately). Drag it, then
   *  click elsewhere / press Enter again to drop it, or Esc to discard. */
  function commitText() {
    if (textEditing && textValue.trim()) {
      const scale = grab?.scaleFactor ?? 1;
      pendingText = {
        tool: 'text',
        color,
        width: lineWidth * scale,
        from: { ...textPos },
        to: { ...textPos },
        text: textValue
      };
      redraw();
    }
    textEditing = false;
    textValue = '';
  }

  /** A transparent always-on-top window can lose OS focus mid-edit. Never
   *  destroy the editor on blur: reclaim focus unless the user really clicked
   *  a toolbar control (those handlers call commitText() first, which flips
   *  textEditing to false before this timeout runs). */
  function handleTextBlur() {
    window.setTimeout(() => {
      if (textEditing && document.activeElement !== textInputEl) {
        textInputEl?.focus({ preventScroll: true });
      }
    }, 0);
  }

  function selectTool(next: Tool) {
    settleText();
    tool = next;
  }

  function selectColor(c: string) {
    settleText();
    color = c;
  }

  function selectWidth(w: number) {
    settleText();
    lineWidth = w;
  }

  function cancelEdit() {
    // Cancel discards the in-progress text AND any movable label.
    textEditing = false;
    textValue = '';
    discardPending();
    onCancel();
  }

  function confirmEdit() {
    settleText();
    confirm();
  }

  function undo() {
    if (pendingText) { discardPending(); return; }
    shapes.pop();
    redraw();
  }

  function clearAll() {
    discardPending();
    shapes = [];
    redraw();
  }

  function confirm() {
    const el = canvasEl;
    if (phase !== 'edit' || !el || !grab) {
      onToast('请先拖出一个选区');
      return;
    }
    finalizePending(); // never lose a movable label when confirming the image
    onCommit(
      el.toDataURL('image/png'),
      el.width,
      el.height,
      rect,
      grab.scaleFactor,
      captureSource
    );
  }

  function handleKey(e: KeyboardEvent) {
    if (phase === 'select') {
      if (e.key === 'Escape') {
        e.preventDefault();
        onCancel();
        return;
      }
      if (e.key === 'Enter' && windowHint && !busy) {
        e.preventDefault();
        void captureRegion(windowHint, 'window');
      }
      return;
    }
    if (textEditing) {
      // An IME candidate-confirm Enter is NOT "commit the annotation".
      if (e.isComposing || e.keyCode === 229) return;
      if (e.key === 'Enter') { e.preventDefault(); e.stopPropagation(); commitText(); return; }
      if (e.key === 'Escape') {
        e.preventDefault(); e.stopPropagation();
        textEditing = false; textValue = ''; redraw();
        return;
      }
      // Fallback: if the native <input> never got OS focus, plain typing
      // still works by appending to our own state (IME needs real focus).
      if (document.activeElement !== textInputEl &&
          !e.ctrlKey && !e.metaKey && !e.altKey && e.key.length === 1) {
        e.preventDefault();
        textValue += e.key;
        redraw();
      }
      return;
    }
    // P0.4: while a confirmed text is still movable, Enter places it,
    // Esc / Ctrl+Z discards it, and Space must NOT hijack the placement.
    if (pendingText) {
      if (e.isComposing || e.keyCode === 229) return;
      if (e.key === 'Enter') { e.preventDefault(); e.stopPropagation(); finalizePending(); return; }
      if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); discardPending(); return; }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z') {
        e.preventDefault(); e.stopPropagation(); discardPending(); return;
      }
      return;
    }
    if (e.key === 'Escape') { e.preventDefault(); onCancel(); return; }
    if (e.key === 'Enter') { e.preventDefault(); confirm(); return; }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z') {
      e.preventDefault();
      undo();
    }
  }
</script>

<svelte:window onkeydown={handleKey} />

<div class="root">
  {#if phase === 'select'}
    <div
      class="mask"
      onpointerdown={beginSelect}
      onpointermove={moveSelect}
      onpointerup={endSelect}
      role="presentation"
    >
      <div class="top-hint glass-soft pill">
        {#if windowHint}
          单击或按 <b>Enter</b> 捕获活动窗口 · 拖动选择区域 · <b>Esc</b> 取消
        {:else}
          拖动选择区域 · <b>Enter</b> 确认图片 · <b>Esc</b> 取消
        {/if}
      </div>
      <button
        class="select-cancel glass-soft pill"
        title="取消 (Esc)"
        onpointerdown={(e) => e.stopPropagation()}
        onclick={onCancel}
      >取消</button>
      {#if windowHint && !dragMoved && !busy}
        <div
          class="window-hint"
          style="left:{windowHint.x}px; top:{windowHint.y}px; width:{windowHint.width}px; height:{windowHint.height}px"
        >
          <span
            class="size-tag"
            style="top:{windowHint.y < 34 ? 8 : -30}px"
          >活动窗口 · 单击捕获 · {Math.round(windowHint.width)} × {Math.round(windowHint.height)}</span>
        </div>
      {/if}
      {#if dragMoved}
        <div
          class="selection"
          style="left:{selRect.x}px; top:{selRect.y}px; width:{selRect.width}px; height:{selRect.height}px"
        >
          <span class="size-tag glass-soft">{Math.round(selRect.width)} × {Math.round(selRect.height)}</span>
        </div>
      {/if}
      {#if busy}<div class="busy glass-soft pill">正在捕获…</div>{/if}
    </div>
  {:else}
    <div class="edit-backdrop"></div>
    <canvas
      bind:this={canvasEl}
      class="capture-canvas"
      style="left:{rect.x}px; top:{rect.y}px; width:{rect.width}px; height:{rect.height}px"
      onpointerdown={beginDraw}
      onpointermove={moveDraw}
      onpointerup={endDraw}
      onpointercancel={endDraw}
    ></canvas>
    <div class="selection-outline" style="left:{rect.x}px; top:{rect.y}px; width:{rect.width}px; height:{rect.height}px"></div>

    <div
      class="toolbar glass"
      style="left:{Math.max(10, Math.min(rect.x, Math.max(10, window.innerWidth - 700)))}px; top:{rect.y + rect.height + 14 + 76 > window.innerHeight ? Math.max(10, rect.y - 70) : rect.y + rect.height + 14}px"
    >
      <div class="row">
        {#each tools as t}
          <button
            class="tool"
            class:active={tool === t.key}
            title="{t.label} · {t.hint}"
            aria-label={t.label}
            onclick={() => selectTool(t.key)}
          >
            <Icon name={t.icon} size={19} />
          </button>
        {/each}
        <span class="divider"></span>
        {#each colors as c}
          <button
            class="swatch"
            class:active={color === c}
            style="background:{c}"
            title={c}
            aria-label="颜色 {c}"
            onclick={() => selectColor(c)}
          ></button>
        {/each}
        <span class="divider"></span>
        {#each [2, 4, 7] as w}
          <button class="weight" class:active={lineWidth === w} title="线宽 {w}" aria-label="线宽 {w}" onclick={() => selectWidth(w)}>
            <i style="width:{w * 2 + 3}px; height:{w}px"></i>
          </button>
        {/each}
      </div>
      <div class="row second">
        <button class="action" title="撤销 Ctrl+Z" onclick={undo}><Icon name="undo" size={15} /> 撤销</button>
        <button class="action" title="清除全部标注" onclick={clearAll}><Icon name="clear" size={15} /> 清除</button>
        <span class="grow"></span>
        <button class="action" onclick={cancelEdit}><Icon name="close" size={15} /> 取消</button>
        <button class="confirm" onclick={confirmEdit}><Icon name="check" size={15} /> 确认</button>
      </div>
    </div>

    {#if textEditing}
      <input
        bind:this={textInputEl}
        bind:value={textValue}
        class="text-input"
        style="left:{textClient.x}px; top:{textClient.y}px; color:{color}"
        placeholder="输入文字后回车，即可拖动"
        autocomplete="off"
        spellcheck="false"
        oninput={redraw}
        onblur={handleTextBlur}
      />
    {/if}

    {#if pendingText}
      <div class="place-hint glass-soft pill">
        <Icon name="drag" size={14} />
        拖动文字到合适位置 · <b>Enter</b> 落定 · <b>Esc</b> 删除
      </div>
    {/if}
  {/if}
</div>

<style>
  .root { position: fixed; inset: 0; }
  .mask { position: absolute; inset: 0; background: rgba(126, 172, 234, 0.30); cursor: crosshair; }
  .top-hint {
    position: absolute; left: 50%; top: 22px; transform: translateX(-50%);
    padding: 9px 20px; font-size: 12px; white-space: nowrap; pointer-events: none;
    border-radius: 999px; color: var(--ob-ink);
    background: rgba(255,255,255,0.90);
    border: 1px solid rgba(255,255,255,0.98);
    box-shadow: 0 8px 22px rgba(45,96,176,0.24);
    backdrop-filter: blur(18px); -webkit-backdrop-filter: blur(18px);
  }
  .top-hint b { color: var(--ob-blue-deep); font-weight: 700; }
  .select-cancel {
    position: absolute; right: 20px; top: 20px; z-index: 5;
    padding: 8px 16px; border-radius: 999px; font-size: 12px; font-weight: 600;
    color: var(--ob-ink); cursor: pointer; pointer-events: auto;
  }
  .select-cancel:hover { filter: brightness(0.97); }
  .selection {
    position: absolute; border: 2px solid #fff;
    background: rgba(255,255,255,0.10);
    box-shadow: 0 0 0 1px rgba(43,124,246,0.65), 0 6px 22px rgba(31,45,77,0.18);
    pointer-events: none;
  }
  .window-hint {
    position: absolute; border: 2px solid #fff;
    background: rgba(255,255,255,0.08);
    box-shadow: 0 0 0 2px rgba(43,124,246,0.85), 0 6px 22px rgba(31,45,77,0.18);
    pointer-events: none;
  }
  .size-tag {
    position: absolute; left: 0; top: -30px; padding: 4px 10px; border-radius: 8px;
    font-size: 11px; font-weight: 650; color: #fff; background: var(--ob-blue);
    box-shadow: 0 3px 10px rgba(43,124,246,0.4);
  }
  .busy {
    position: absolute; left: 50%; top: 50%; transform: translate(-50%,-50%);
    padding: 10px 18px; border-radius: 999px; color: var(--ob-ink); font-weight: 600;
  }
  .edit-backdrop { position: absolute; inset: 0; background: rgba(206, 228, 255, 0.72); }
  .capture-canvas {
    position: absolute; cursor: crosshair;
    box-shadow: 0 16px 46px rgba(31,45,77,0.35);
    image-rendering: auto;
  }
  .selection-outline {
    position: absolute; border: 1.5px solid rgba(43,124,246,0.85); pointer-events: none;
  }
  .toolbar {
    position: absolute; padding: 8px 10px; border-radius: 16px; z-index: 5;
    max-width: 690px; color: var(--ob-ink);
  }
  .row { display: flex; align-items: center; gap: 5px; }
  .row.second { margin-top: 7px; padding-top: 7px; border-top: 1px solid rgba(43,124,246,0.16); }
  .tool {
    width: 32px; height: 32px; border-radius: 10px;
    display: grid; place-items: center; color: var(--ob-blue);
    background: rgba(255,255,255,0.82);
    border: 1px solid rgba(255,255,255,0.98);
    box-shadow: 0 2px 7px rgba(45,96,176,0.14), inset 0 1px 0 #fff;
    transition: transform 140ms ease, box-shadow 140ms ease;
  }
  .tool:hover { transform: translateY(-2px); box-shadow: 0 6px 14px rgba(43,124,246,0.24); }
  .tool.active {
    background: linear-gradient(150deg, #4b93ff, #2b6fe4);
    box-shadow: 0 4px 14px rgba(43,124,246,0.42), inset 0 1px 0 rgba(255,255,255,0.5);
  }
  .tool.active :global(svg) { color: #fff !important; }
  .tool.active :global(svg [stroke]) { stroke: #fff; }
  .tool.active :global(svg [fill]:not([fill='none'])) { fill: rgba(255,255,255,0.92); }
  .swatch { width: 18px; height: 18px; border-radius: 50%; border: 1.5px solid #fff; box-shadow: 0 1px 4px rgba(31,45,77,0.22); }
  .swatch.active { box-shadow: 0 0 0 2px var(--ob-blue), 0 0 0 4px rgba(43,124,246,0.22); }
  .weight { width: 27px; height: 27px; border-radius: 8px; display: grid; place-items: center; }
  .weight i { display: block; background: var(--ob-blue); border-radius: 3px; }
  .weight.active { background: rgba(43,124,246,0.16); }
  .divider { width: 1px; height: 19px; margin: 0 5px; background: rgba(43,124,246,0.20); }
  .grow { flex: 1; }
  .action {
    display: flex; align-items: center; gap: 4px;
    padding: 5px 9px; border-radius: 8px; font-size: 11px; color: var(--ob-ink);
  }
  .action:hover { background: rgba(43,124,246,0.12); }
  .confirm {
    display: flex; align-items: center; gap: 5px;
    padding: 6px 15px; border-radius: 9px; font-size: 11px; font-weight: 650;
    background: linear-gradient(135deg, #4b93ff, #2b6fe4); color: #fff;
    box-shadow: 0 4px 14px rgba(43,124,246,0.42);
  }
  .confirm :global(svg [stroke]) { stroke: #fff; }
  .confirm:hover { filter: brightness(1.08); }
  .place-hint {
    position: absolute; left: 50%; bottom: 26px; transform: translateX(-50%);
    display: flex; align-items: center; gap: 6px;
    padding: 7px 16px; border-radius: 999px;
    font-size: 11px; font-weight: 600; color: var(--ob-ink);
    white-space: nowrap; z-index: 12; pointer-events: none;
  }
  .place-hint b { color: var(--ob-blue-deep); }
  .text-input {
    position: absolute; z-index: 9; min-width: 170px; padding: 5px 9px;
    background: rgba(255,255,255,0.96); border: 1px solid rgba(43,124,246,0.55);
    border-radius: 8px; font-size: 16px; font-weight: 650; outline: none;
    color: var(--ob-ink); box-shadow: 0 6px 18px rgba(45,96,176,0.24);
    /* #app sets user-select:none; an input must opt back in or WebView2 may
       refuse keystrokes even when it has DOM focus. */
    user-select: text; -webkit-user-select: text;
    pointer-events: auto;
  }
</style>
