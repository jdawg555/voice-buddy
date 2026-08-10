import { useEffect, useRef, useState } from "react";
import { Square, Loader2, X, Check } from "lucide-react";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

type Phase = "idle" | "recording" | "transcribing" | "done" | "error";

// Keep idle large enough to hit. Active size matches Rust apply_flow_bar_size.
const IDLE = { w: 52, h: 16 };
const ACTIVE = { w: 152, h: 26 };
const EXPAND_MS = 200;
const BAR_COUNT = 8;

function sizeFor(phase: Phase, hovered: boolean): { w: number; h: number } {
  if (phase === "idle" && !hovered) return IDLE;
  return ACTIVE;
}

const FlowBar = () => {
  const [phase, setPhase] = useState<Phase>("idle");
  const [statusText, setStatusText] = useState("");
  const [elapsed, setElapsed] = useState(0);
  const [hovered, setHovered] = useState(false);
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

  const resize = (phase: Phase, hovered: boolean, delayCollapse: boolean) => {
    const next = sizeFor(phase, hovered);
    if (resizeTimer.current != null) {
      window.clearTimeout(resizeTimer.current);
      resizeTimer.current = null;
    }
    const apply = () => {
      invoke("set_flow_bar_size", { width: next.w, height: next.h }).catch(
        (err) => console.warn("[flow-bar] resize failed", err),
      );
    };
    if (delayCollapse && next.w <= IDLE.w + 1) {
      resizeTimer.current = window.setTimeout(apply, EXPAND_MS);
    } else {
      apply();
    }
  };

  const flashThenIdle = (next: Phase, ms: number) => {
    setPhase(next);
    window.setTimeout(() => {
      if (phaseRef.current === next) setPhase("idle");
    }, ms);
  };

  const showError = (text: string) => {
    setStatusText(text);
    flashThenIdle("error", 2400);
  };

  useEffect(() => {
    const win = getCurrentWindow();
    win.setIgnoreCursorEvents(false).catch(() => {});
    win.show().catch(() => {});
    suppressMain();
    resize("idle", false, false);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    resize(phase, hovered, phase === "idle" && !hovered);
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
      const next = e.payload.phase;
      if (e.payload.text) setStatusText(e.payload.text);
      if (next === "done") flashThenIdle("done", 650);
      else if (next === "error") showError(e.payload.text || "error");
      else setPhase(next);
    }).then((u) => unsubs.push(u));

    listen("history-update-payload", (e: { payload?: { action?: string } }) => {
      if (
        e.payload?.action === "added" &&
        phaseRef.current === "transcribing"
      ) {
        flashThenIdle("done", 650);
      }
    }).then((u) => unsubs.push(u));

    listen<boolean>("voice-recording-active", (e) => {
      // Don't fight done/error/transcribing — that expand/collapse flicker
      // is the pill "glitching" after Option+Space / paste.
      if (e.payload) {
        if (
          phaseRef.current === "idle" ||
          phaseRef.current === "done" ||
          phaseRef.current === "error"
        ) {
          setPhase("recording");
        }
      } else if (phaseRef.current === "recording") {
        setPhase("transcribing");
      }
    }).then((u) => unsubs.push(u));

    listen<{ error_type?: string }>("recording-error", (e) => {
      const t = e.payload?.error_type;
      if (t === "model_not_selected") showError("need model");
      else if (t === "transcription_failed") showError("failed");
      else if (t === "microphone_permission_denied") showError("mic blocked");
      else if (t === "no_input_device") showError("no mic");
      else showError("error");
    }).then((u) => unsubs.push(u));

    listen<number[]>("mic-level", (e) => {
      const incoming = e.payload || [];
      const next = smoothedRef.current.map((prev, i) => {
        const t = Math.max(0, Math.min(1, incoming[i] ?? 0));
        return prev * 0.55 + t * 0.45;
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
    if (busyRef.current || phase === "transcribing" || phase === "done") return;
    if (phase === "error") {
      setPhase("idle");
      return;
    }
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
      showError("error");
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

  const idle = phase === "idle" && !hovered;
  const shell = sizeFor(phase, hovered);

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
              : phase === "error"
                ? statusText || "Error"
                : "Dictate"
        }
        aria-label={
          phase === "recording" ? "Stop dictation" : "Start dictation"
        }
        onClick={() => {
          void toggle();
        }}
        onKeyDown={(e) => {
          if (e.key === "Enter" || e.key === " ") {
            e.preventDefault();
            void toggle();
          }
        }}
        style={{
          width: Math.max(8, shell.w - 4),
          height: Math.max(8, shell.h - 4),
          transition: `width ${EXPAND_MS}ms ease-out, height ${EXPAND_MS}ms ease-out`,
        }}
        className={[
          "flex items-center justify-center select-none",
          "rounded-full cursor-pointer",
          "border border-white/14",
          "backdrop-blur-md",
          "shadow-[0_3px_12px_rgba(0,0,0,0.25)]",
          "outline-none overflow-hidden",
          "bg-[#0f0f0fcc]",
          idle ? "px-0" : "gap-1.5 px-2.5",
        ].join(" ")}
      >
        {phase === "idle" && <span className="sr-only">Dictate</span>}

        {phase === "recording" && (
          <>
            <button
              type="button"
              aria-label="Cancel"
              title="Cancel"
              className="flex items-center justify-center w-5 h-5 rounded text-white/70 hover:bg-white/10 shrink-0"
              onClick={(e) => {
                e.preventDefault();
                e.stopPropagation();
                void cancelRecording();
              }}
            >
              <X className="w-3 h-3" strokeWidth={2.5} />
            </button>
            <div className="flex items-end justify-center gap-[2.5px] h-3.5 flex-1 min-h-[14px]">
              {levels.map((lvl, i) => {
                // Pixel heights read clearer than % inside a short flex row.
                const px = Math.round(3 + Math.min(1, Math.max(0, lvl)) * 11);
                return (
                  <span
                    key={i}
                    className="w-[2.5px] rounded-full bg-white/90"
                    style={{
                      height: `${px}px`,
                      transition: "height 70ms linear",
                      opacity: 0.35 + Math.min(1, lvl) * 0.65,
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
            <span className="font-mono text-[0.62rem] text-white/75 tabular-nums shrink-0">
              {String(elapsed).padStart(2, "0")}s
            </span>
          </>
        )}

        {phase === "transcribing" && (
          <>
            <Loader2 className="w-3 h-3 text-white/80 animate-spin shrink-0" />
            <span className="font-mono text-[0.6rem] text-white/75 uppercase tracking-[0.08em] flex-1 text-center truncate">
              {statusText || "…"}
            </span>
          </>
        )}

        {phase === "done" && (
          <Check className="w-3.5 h-3.5 text-white/85" strokeWidth={2.5} />
        )}

        {phase === "error" && (
          <span className="font-mono text-[0.6rem] text-white/75 uppercase tracking-[0.06em] truncate px-1">
            {statusText || "error"}
          </span>
        )}
      </div>
    </div>
  );
};

export default FlowBar;
