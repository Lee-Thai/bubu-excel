import { vi } from "./shared/i18n/vi";
import { ImeSpike } from "./features/ime-spike/ImeSpike";
import "./App.css";

export default function App() {
  return (
    <div className="app">
      <header className="app-title">{vi.appName}</header>
      <main className="app-body">
        <p>{vi.emptyApp}</p>
        <ImeSpike />
      </main>
    </div>
  );
}
