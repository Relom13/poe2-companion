import { MainDashboard } from "./windows/MainDashboard";
import { OverlayPopup } from "./windows/OverlayPopup";

export function App() {
  const params = new URLSearchParams(window.location.search);
  const mode = params.get("window");

  if (mode === "overlay") {
    return <OverlayPopup />;
  }
  return <MainDashboard />;
}

export default App;
