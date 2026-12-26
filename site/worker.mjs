// 画面が固まらないよう、計算は裏側（Worker）で動かす
import { runSolver } from "./solver.mjs";

self.onmessage = async e => {
  try {
    const res = await fetch("./craft_macro.wasm");
    if (!res.ok) throw new Error("計算プログラムを読み込めませんでした（HTTP " + res.status + "）");
    const bytes = await res.arrayBuffer();
    let last = 0;
    const result = await runSolver(bytes, e.data, {
      onProgress: n => {
        const now = performance.now();
        if (now - last < 200) return;
        last = now;
        self.postMessage({ type: "progress", count: n });
      },
      onSolution: solution => self.postMessage({ type: "solution", solution }),
    });
    self.postMessage({ type: "done", result });
  } catch (err) {
    self.postMessage({ type: "done", result: { status: "error", message: err.message, seconds: 0, memoryMB: 0 } });
  }
};
