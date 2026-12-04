import { useEffect, useRef, useState, type MouseEvent as ReactMouseEvent, type PointerEvent as ReactPointerEvent } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { createWindowGesture } from "../services/windowGesture";

interface Options {
  enabled: boolean;
  draggable: boolean;
  onClick(): void;
}

/** Shared by the compact widget and pet. Controls opt out with data-no-window-gesture. */
export function useWindowGesture(options: Options) {
  const latest = useRef(options);
  latest.current = options;
  const mounted = useRef(false);
  const [dragError, setDragError] = useState(false);
  const controller = useRef<ReturnType<typeof createWindowGesture> | null>(null);
  if (!controller.current) controller.current = createWindowGesture({
    enabled: () => latest.current.enabled,
    draggable: () => latest.current.draggable,
    startDragging: () => getCurrentWindow().startDragging(),
    onClick: () => latest.current.onClick(),
    onInteraction: () => { if (mounted.current) setDragError(false); },
    onDragError: () => { if (mounted.current) setDragError(true); },
  });
  const gesture = controller.current;

  useEffect(() => {
    mounted.current = true;
    gesture.activate();
    return () => { mounted.current = false; gesture.dispose(); };
  }, [gesture]);

  const surfaceProps = {
    onPointerDown: (event: ReactPointerEvent<HTMLElement>) => {
      if ((event.target as Element).closest("[data-no-window-gesture]")) return;
      if (gesture.down(event, event.currentTarget)) event.preventDefault();
    },
    onPointerMove: (event: ReactPointerEvent<HTMLElement>) => gesture.move(event),
    onPointerUp: (event: ReactPointerEvent<HTMLElement>) => gesture.up(event),
    onPointerCancel: () => gesture.cancel(),
    onLostPointerCapture: () => gesture.cancel(),
  };

  const dragHandleProps = {
    "data-no-window-gesture": true,
    onPointerDown: (event: ReactPointerEvent<HTMLElement>) => {
      event.stopPropagation();
      if (gesture.dragHandle(event)) event.preventDefault();
    },
    onClick: (event: ReactMouseEvent<HTMLElement>) => event.stopPropagation(),
  };

  return { surfaceProps, dragHandleProps, dragError };
}
