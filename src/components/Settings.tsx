import { useState } from "react";
import { useTranslation } from "react-i18next";
import { setLanguage } from "../locales/i18n";

interface SettingsProps {
  onClose?: () => void;
}

/** 设置页：语言、省电、置顶、更新检查、日志目录。 */
export function Settings({ onClose }: SettingsProps) {
  const { t, i18n } = useTranslation();
  const [powerSave, setPowerSave] = useState(false);
  const [alwaysOnTop, setAlwaysOnTop] = useState(false);
  const [autoUpdate, setAutoUpdate] = useState(true);
  const [updateStatus, setUpdateStatus] = useState("");

  const checkUpdate = async () => {
    // 三段式交互的入口；真正实现在 C17 的 updater 命令中。
    setUpdateStatus(t("settings.networkError"));
  };

  return (
    <div className="settings" data-testid="settings">
      <div className="settings-header">
        <h2>{t("settings.title")}</h2>
        {onClose && <button onClick={onClose} aria-label="close">×</button>}
      </div>

      <label className="setting-row">
        <span>{t("settings.language")}</span>
        <select
          value={i18n.language}
          onChange={(e) => setLanguage(e.target.value as "zh-CN" | "en")}
          data-testid="language-select"
        >
          <option value="zh-CN">简体中文</option>
          <option value="en">English</option>
        </select>
      </label>

      <label className="setting-row">
        <span>{t("settings.powerSave")}</span>
        <input type="checkbox" checked={powerSave} onChange={(e) => setPowerSave(e.target.checked)} />
      </label>

      <label className="setting-row">
        <span>{t("settings.alwaysOnTop")}</span>
        <input type="checkbox" checked={alwaysOnTop} onChange={(e) => setAlwaysOnTop(e.target.checked)} />
      </label>

      <label className="setting-row">
        <span>{t("settings.autoUpdate")}</span>
        <input type="checkbox" checked={autoUpdate} onChange={(e) => setAutoUpdate(e.target.checked)} />
      </label>

      <div className="setting-row">
        <button onClick={() => void checkUpdate()}>{t("settings.checkUpdate")}</button>
        {updateStatus && <span className="muted">{updateStatus}</span>}
      </div>
    </div>
  );
}
