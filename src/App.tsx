import { lazy, Suspense } from "react";

const MainDashboard = lazy(() =>
  import("./windows/MainDashboard").then((m) => ({ default: m.MainDashboard }))
);

const OverlayPopup = lazy(() =>
  import("./windows/OverlayPopup").then((m) => ({ default: m.OverlayPopup }))
);

function WindowFallback({ isOverlay }: { isOverlay: boolean }) {
  return (
    <div
      className={`flex h-screen w-screen items-center justify-center text-xs text-stone-400 ${
        isOverlay ? "bg-transparent" : "bg-stone-950"
      }`}
    >
      Loading...
    </div>
  );
}

export function App() {
  const params = new URLSearchParams(window.location.search);
  const isOverlay = params.get("window") === "overlay";

  return (
    <Suspense fallback={<WindowFallback isOverlay={isOverlay} />}>
      {isOverlay ? <OverlayPopup /> : <MainDashboard />}
    </Suspense>
  );
}

export default App;
