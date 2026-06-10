import { useCleanStore } from "./store/cleanStore";
import { Home } from "./pages/Home";
import { Result } from "./pages/Result";
import { Cleaning } from "./pages/Cleaning";
import { Done } from "./pages/Done";

export default function App() {
  const page = useCleanStore((s) => s.page);
  return (
    <div className="h-screen overflow-hidden">
      {page === "home" && <Home />}
      {page === "result" && <Result />}
      {page === "cleaning" && <Cleaning />}
      {page === "done" && <Done />}
    </div>
  );
}
