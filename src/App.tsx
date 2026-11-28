import "./App.css";
import "./locales/i18n";
import { Dashboard } from "./components/Dashboard";

/** Pulse 只有一个主窗口，直接进入全面监控台。 */
export default function App() {
  return <Dashboard />;
}
