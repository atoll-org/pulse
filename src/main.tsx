import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";

// 纯浏览器预览（无 Tauri 注入）时用模拟数据验证布局；Tauri 内不会走到这里。
if (import.meta.env.DEV && !("__TAURI_INTERNALS__" in window)) {
  const { startDevMock } = await import("./devMock");
  startDevMock();
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
