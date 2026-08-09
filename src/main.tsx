import React from "react";
import ReactDOM from "react-dom/client";
import { platform } from "@tauri-apps/plugin-os";
import { getCurrentWindow } from "@tauri-apps/api/window";
import App from "./App";
import FlowBar from "./components/FlowBar";

import "./i18n";
import { useModelStore } from "./stores/modelStore";

class ErrorBoundary extends React.Component<
  { children: React.ReactNode },
  { error: Error | null }
> {
  state = { error: null as Error | null };
  static getDerivedStateFromError(error: Error) {
    return { error };
  }
  render() {
    if (this.state.error) {
      return (
        <div style={{ padding: 24, fontFamily: "monospace", fontSize: 13 }}>
          <h2 style={{ color: "red" }}>Voice Buddy crashed</h2>
          <pre style={{ whiteSpace: "pre-wrap" }}>
            {this.state.error.message}
            {"\n\n"}
            {this.state.error.stack}
          </pre>
        </div>
      );
    }
    return this.props.children;
  }
}

let isFlowBar = false;
try {
  document.documentElement.dataset.platform = platform();
  const windowLabel = getCurrentWindow().label;
  isFlowBar = windowLabel === "flow-bar";
  if (isFlowBar) {
    document.documentElement.dataset.surface = "flow-bar";
  } else {
    useModelStore.getState().initialize();
  }
} catch (e) {
  console.error("Voice Buddy init error:", e);
  document.getElementById("root")!.innerHTML =
    `<pre style="padding:24px;color:red;font-size:13px">Init error: ${e}</pre>`;
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <ErrorBoundary>{isFlowBar ? <FlowBar /> : <App />}</ErrorBoundary>
  </React.StrictMode>,
);
