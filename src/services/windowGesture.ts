/** Click/drag arbitration without timers or assumptions about native drag duration. */
export interface WindowPointer {
  pointerId: number;
  button: number;
  buttons: number;
  clientX: number;
  clientY: number;
}

export interface PointerCaptureTarget {
  setPointerCapture(pointerId: number): void;
  hasPointerCapture(pointerId: number): boolean;
  releasePointerCapture(pointerId: number): void;
}

interface GestureOptions {
  enabled(): boolean;
  draggable(): boolean;
  startDragging(): Promise<void>;
  onClick(): void;
  onInteraction?(): void;
  onDragError(): void;
}

const DRAG_DISTANCE = 4;

export function createWindowGesture(options: GestureOptions) {
  let press: { pointer: Pick<WindowPointer, "pointerId" | "clientX" | "clientY">; target: PointerCaptureTarget } | null = null;
  let nativePending = false;
  let generation = 0;
  let disposed = false;

  const cancel = () => {
    const previous = press;
    // Clear before releasing: releasePointerCapture can synchronously emit a
    // lost-capture event that calls cancel again.
    press = null;
    if (!previous) return;
    try {
      if (previous.target.hasPointerCapture(previous.pointer.pointerId)) {
        previous.target.releasePointerCapture(previous.pointer.pointerId);
      }
    } catch { /* The WebView can have already released or removed the target. */ }
  };

  const beginNativeDrag = () => {
    cancel();
    if (disposed || nativePending || !options.enabled() || !options.draggable()) return;
    nativePending = true;
    const currentGeneration = ++generation;
    options.onInteraction?.();
    const failed = () => {
      if (!disposed && generation === currentGeneration) options.onDragError();
    };
    const finished = () => {
      if (generation === currentGeneration) nativePending = false;
    };
    // Invoke directly from the pointer event while the physical button is
    // still down. A delayed long-press callback is unreliable for native drag.
    try {
      void options.startDragging().catch(failed).finally(finished);
    } catch {
      failed();
      finished();
    }
  };

  return {
    down(pointer: WindowPointer, target: PointerCaptureTarget) {
      cancel();
      if (disposed || nativePending || !options.enabled() || pointer.button !== 0) return false;
      options.onInteraction?.();
      press = { pointer: { pointerId: pointer.pointerId, clientX: pointer.clientX, clientY: pointer.clientY }, target };
      try { target.setPointerCapture(pointer.pointerId); } catch { /* Mouse events can still arrive locally. */ }
      return true;
    },
    move(pointer: WindowPointer) {
      if (!press || pointer.pointerId !== press.pointer.pointerId) return;
      if (!options.enabled() || (pointer.buttons & 1) === 0) { cancel(); return; }
      const distance = Math.hypot(pointer.clientX - press.pointer.clientX, pointer.clientY - press.pointer.clientY);
      if (options.draggable() && distance >= DRAG_DISTANCE) beginNativeDrag();
    },
    up(pointer: WindowPointer) {
      if (!press || pointer.pointerId !== press.pointer.pointerId || pointer.button !== 0) return;
      const distance = Math.hypot(pointer.clientX - press.pointer.clientX, pointer.clientY - press.pointer.clientY);
      cancel();
      if (!disposed && options.enabled() && distance < DRAG_DISTANCE) options.onClick();
    },
    dragHandle(pointer: WindowPointer) {
      if (disposed || pointer.button !== 0 || !options.enabled() || !options.draggable()) return false;
      beginNativeDrag();
      return true;
    },
    cancel,
    activate() { disposed = false; generation++; nativePending = false; },
    dispose() { cancel(); disposed = true; generation++; nativePending = false; },
  };
}
