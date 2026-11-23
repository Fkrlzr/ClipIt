import { useEffect } from "react";
import {
  onAnalysisProgress,
  onChatReady,
  onChatStatus,
  onExportDone,
  onExportError,
  onExportProgress,
  onSegmentProgress,
} from "./api";
import { useStore } from "./store";
import { Home } from "./screens/Home";
import { Editor } from "./screens/Editor";
import { SettingsDialog } from "./components/SettingsDialog";

export default function App() {
  const {
    project,
    init,
    reanalyze,
    setLoadingProgress,
    setSegmentProgress,
    setExportProgress,
    setExportDone,
    setExportError,
  } = useStore();

  useEffect(() => {
    init();

    const unlisteners = [
      onAnalysisProgress((p) => {
        setLoadingProgress(p.stage, p.message);
      }),
      onChatReady((pid) => {
        const cur = useStore.getState().project;
        if (cur && cur.id === pid) {
          useStore.setState({ chatStatus: "ready" });
          reanalyze();
        }
      }),
      onChatStatus((p) => {
        const cur = useStore.getState().project;
        if (cur && cur.id === p.projectId) {
          useStore.setState({ chatStatus: p.status });
        }
      }),
      onSegmentProgress((p) => {
        setSegmentProgress(p.clipId, p.pct);
      }),
      onExportProgress((p) => {
        setExportProgress(p.clipId, p.pct, p.status);
      }),
      onExportDone((p) => {
        setExportDone(p.clipId, p.path);
      }),
      onExportError((p) => {
        setExportError(p.clipId, p.message);
      }),
    ];

    return () => {
      unlisteners.forEach((u) => u.then((fn) => fn()));
    };
  }, []);

  return (
    <>
      {project ? <Editor /> : <Home />}
      <SettingsDialog />
    </>
  );
}
