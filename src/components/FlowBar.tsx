import { useEffect, useRef, useState } from "react";
import { Square, Loader2, Mic, X } from "lucide-react";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

type Phase = "idle" | "recording" | "transcribing" | "done";

const COLLAPSED = { w: 48, h: 12 };
const EXPANDED = { w: 176, h: 24 };
const TRANSCRIBING = { w: 132, h: 24 };
const DONE = { w: 80, h: 24 };
const EXPAND_MS = 200;

function sizeFor(phase: Phase, hovered: boolean): { w: number; h: number } {
  if (phase === "recording") return EXPANDED;
  if (phase === "transcribing") return TRANSCRIBING;
  if (phase === "done") return DONE;
  if (hovered) return EXPANDED;
  return COLLAPSED;
}

/**
 * Slim collapsed pill → expands on hover. Window size tracks the pill so
 * empty chrome never steals clicks or activates the main settings window.
 */
const FlowBar = () => {
  const [phase, setPhase] = useState<Phase>("idle");
  const [statusText, setStatusText] = useState("");
  const [elapsed, setElapsed] = useState(0);
  const [hovered, setHovered] = useState(false);
  const BAR_COUNT = 8;
  const [levels, setLevels] = useState<number[]>(() =>
    Array(BAR_COUNT).fill(0),
  );
  const smoothedRef = useRef<number[]>(Array(BAR_COUNT).fill(0));
  const phaseRef = useRef<Phase>("idle");
  phaseRef.current = phase;
  const busyRef = useRef(false);
  const resizeTimer = useRef<number | null>(null);

  const suppressMain = () => {
    invoke("suppress_main_activation").catch(() => {});
  };

  const syncWindowSize = (phase: Phase, hovered: boolean, delayCollapse: boolean) => {
    const next = sizeFor(phase, hovered);
    if (resizeTimer.current != null) {
      window.clearTimeout(resizeTimer.current);
      resizeTimer.current = null;
    }
    const apply = () => {
      invoke("set_flow_bar_size", { width: next.w, height: next.h }).catch(
        () => {},
      );
    };
    // Grow immediately; shrink after CSS collapse finishes.
    if (delayCollapse && next.w <= COLLAPSED.w + 1) {
      resizeTimer.current = window.setTimeout(apply, EXPAND_MS);
    } else {
      apply();
    }
  };

  useEffect(() => {
    const win = getCurrentWindow();
    win.setIgnoreCursorEvents(false).catch(() => {});
    suppressMain();
    syncWindowSize("idle", false, false);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    syncWindowSize(phase, hovered, phase === "idle" && !hovered);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [phase, hovered]);

  useEffect(() => {
    if (phase !== "recording") return;
    const start = Date.now();
    const id = setInterval(() => {
      setElapsed(Math.floor((Date.now() - start) / 1000));
    }, 250);
    return () => clearInterval(id);
  }, [phase]);

  useEffect(() => {
    if (phase !== "transcribing") return;
    const id = setTimeout(() => setPhase("idle"), 60_000);
    return () => clearTimeout(id);
  }, [phase]);

  useEffect(() => {
    const unsubs: Array<() => void> = [];

    listen<{ phase: Phase; text?: string }>("flow-bar:phase", (e) => {
      setPhase(e.payload.phase);
      setStatusText(e.payload.text || "");
      if (e.payload.phase === "done") {
        window.setTimeout(() => {
          if (phaseRef.current === "done") setPhase("idle");
        }, 800);
      }
    }).then((u) => unsubs.push(u));

    listen("history-update-payload", (e: { payload?: { action?: string } }) => {
      if (e.payload?.action === "added") {
        setPhase("done");
        window.setTimeout(() => {
          if (phaseRef.current === "done") setPhase("idle");
        }, 800);
      }
    }).then((u) => unsubs.push(u));

    listen<boolean>("voice-recording-active", (e) => {
      if (e.payload) {
        setPhase("recording");
      } else if (phaseRef.current === "recording") {
        setPhase("transcribing");
      }
    }).then((u) => unsubs.push(u));

    listen<number[]>("mic-level", (e) => {
      const incoming = e.payload || [];
      const next = smoothedRef.current.map((prev, i) => {
        const t = incoming[i] ?? 0;
        return prev * 0.6 + t * 0.4;
      });
      smoothedRef.current = next;
      setLevels(next.slice(0, BAR_COUNT));
    }).then((u) => unsubs.push(u));

    return () => unsubs.forEach((fn) => fn());
  }, []);

  useEffect(() => {
    if (phase !== "recording") {
      smoothedRef.current = Array(BAR_COUNT).fill(0);
      setLevels(Array(BAR_COUNT).fill(0));
      setElapsed(0);
    }
  }, [phase]);

  const toggle = async () => {
    if (busyRef.current || phase === "transcribing") return;
    busyRef.current = true;
    suppressMain();
    try {
      if (phaseRef.current === "recording") {
        setPhase("transcribing");
        await invoke("record_stop");
      } else {
        setPhase("recording");
        await invoke("record_start");
      }
    } catch (err) {
      console.warn("[flow-bar] toggle failed", err);
      setPhase("idle");
    } finally {
      busyRef.current = false;
    }
  };

  const cancelRecording = async () => {
    suppressMain();
    try {
      await invoke("cancel_operation");
    } catch (err) {
      console.warn("[flow-bar] cancel failed", err);
    }
    setPhase("idle");
  };

  const collapsed = phase === "idle" && !hovered;
  const shellSize = sizeFor(phase, hovered);

  return (
    <div
      className="w-full h-full flex items-center justify-center"
      style={{ backgroundColor: "rgba(0, 0, 0, 0.01)" }}
      onMouseEnter={() => {
        setHovered(true);
        suppressMain();
      }}
      onMouseLeave={() => setHovered(false)}
      onPointerDown={() => suppressMain()}
    >
      <div
        role="button"
        tabIndex={0}
        title={
          phase === "recording"
            ? "Click to stop"
            : phase === "transcribing"
              ? "Transcribing…"
              : "Dictate"
        }
        aria-label={
          phase === "recording" ? "Stop dictation" : "Start dictation"
        }
        onClick={() => {
          void toggle();
        }}
        style={{
          width: shellSize.w - 4,
          height: shellSize.h - 4,
          transition: `width ${EXPAND_MS}ms ease-out, height ${EXPAND_MS}ms ease-out`,
        }}
        className={[
          "flex items-center justify-center select-none",
          "rounded-full cursor-pointer",
          "border border-white/15",
          "backdrop-blur-md",
          "shadow-[0_4px_14px_rgba(0,0,0,0.28)]",
          "outline-none overflow-hidden",
          phase === "recording"
            ? "bg-[#1f2230aa] gap-1.5 px-2.5"
            : "bg-[#0f0f0f66]",
          collapsed ? "gap-0 px-0" : "gap-1.5 px-2.5",
        ].join(" ")}
      >
        {collapsed && (
          <span className="block w-3.5 h-[2px] rounded-full bg-white/45" />
        )}

        {phase === "idle" && !collapsed && (
          <Mic className="w-3 h-3 text-white/75" strokeWidth={2.2} />
        )}

        {phase === "recording" && (
          <>
            <button
              type="button"
              aria-label="Cancel"
              title="Cancel"
              className="flex items-center justify-center w-5 h-5 rounded text-white/80 hover:bg-white/10 shrink-0"
              onClick={(e) => {
                e.preventDefault();
                e.stopPropagation();
                void cancelRecording();
              }}
            >
              <X className="w-3 h-3" strokeWidth={2.5} />
            </button>
            <div className="flex items-center gap-[2.5px] h-4 flex-1 justify-center">
              {levels.map((lvl, i) => {
                const pct = Math.max(15, Math.min(100, lvl * 180));
                return (
                  <span
                    key={i}
                    className="w-[2.5px] bg-white rounded-full"
                    style={{
                      height: `${pct}%`,
                      transition: "height 50ms linear",
                    }}
                  />
                );
              })}
            </div>
            <button
              type="button"
              aria-label="Stop"
              title="Stop"
              className="flex items-center justify-center w-5 h-5 rounded text-white hover:bg-white/10 shrink-0"
              onClick={(e) => {
                e.preventDefault();
                e.stopPropagation();
                void toggle();
              }}
            >
              <Square
                className="w-2.5 h-2.5"
                strokeWidth={3}
                fill="currentColor"
              />
            </button>
            <span className="font-mono text-[0.62rem] text-white/80 tabular-nums shrink-0">
              {String(elapsed).padStart(2, "0")}s
            </span>
          </>
        )}

        {phase === "transcribing" && (
          <>
            <Loader2 className="w-3 h-3 text-white animate-spin shrink-0" />
            <span className="font-mono text-[0.62rem] font-medium text-white uppercase tracking-[0.06em] flex-1 text-center truncate">
              {statusText || "transcribing"}
            </span>
          </>
        )}

        {phase === "done" && (
          <span className="font-mono text-[0.62rem] font-medium text-emerald-300 uppercase tracking-[0.06em] flex-1 text-center">
            done
          </span>
        )}
      </div>
    </div>
  );
};

export default FlowBar;
