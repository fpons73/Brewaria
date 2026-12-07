import { useEffect, useRef } from "react";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";

import type { ImportProgress } from "@/lib/import";

const inTauri = () => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

type Unlisten = () => void;

/** An unlisten that fails (window already closing) must not break unmounting. */
function safely(unlisten: Unlisten) {
  try {
    // Tauri's unlisten may be async; a rejection is as harmless as a throw.
    void Promise.resolve(unlisten() as unknown).catch(() => undefined);
  } catch {
    // Nothing left to clean up.
  }
}

/** Subscribes while mounted; the subscription may resolve after unmount, so it is undone then. */
function useSubscription(subscribe: () => Promise<Unlisten>, enabled: boolean) {
  useEffect(() => {
    if (!enabled || !inTauri()) return;
    let unlisten: Unlisten | undefined;
    let active = true;
    // `then(subscribe)` also turns a synchronous throw into a handled rejection.
    Promise.resolve()
      .then(subscribe)
      .then((fn) => (active ? (unlisten = fn) : safely(fn)))
      .catch(() => undefined);
    return () => {
      active = false;
      if (unlisten) safely(unlisten);
    };
  }, [subscribe, enabled]);
}

/** Files dropped on the window (Tauri gives real paths; the DOM drop event does not). */
export function useFileDrop(onDrop: (paths: string[]) => void, onHover: (over: boolean) => void, enabled = true) {
  const handlers = useRef({ onDrop, onHover });
  handlers.current = { onDrop, onHover };
  const subscribe = useRef(() =>
    getCurrentWebview().onDragDropEvent((event) => {
      const { payload } = event;
      if (payload.type === "drop") {
        handlers.current.onHover(false);
        handlers.current.onDrop(payload.paths);
      } else {
        handlers.current.onHover(payload.type !== "leave");
      }
    }),
  ).current;
  useSubscription(subscribe, enabled);
}

/** `import-progress` events emitted by `run_import`. */
export function useImportProgress(onProgress: (progress: ImportProgress) => void, enabled: boolean) {
  const handler = useRef(onProgress);
  handler.current = onProgress;
  const subscribe = useRef(() =>
    listen<ImportProgress>("import-progress", (event) => handler.current(event.payload)),
  ).current;
  useSubscription(subscribe, enabled);
}
