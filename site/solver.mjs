// 計算プログラム（craft_macro.wasm）を呼び出す部品。画面とGitHub上の動作確認の両方で使う。

// lib.rs の solve に渡す順番
const ORDER = [
  "craftsmanship", "control", "cp", "level", "manipulation",
  "recipeLevel", "maxProgress", "maxQuality", "maxDurability",
  "progressDiv", "qualityDiv", "progressMod", "qualityMod",
];

export async function runSolver(wasmBytes, input, { onProgress = () => {}, onSolution = () => {} } = {}) {
  let memory;
  let lastLog = "";
  const read = (ptr, len) => new TextDecoder().decode(new Uint8Array(memory.buffer, ptr >>> 0, len >>> 0));
  const { instance } = await WebAssembly.instantiate(wasmBytes, {
    env: {
      js_progress: n => onProgress(n >>> 0),
      js_solution: (ptr, len) => onSolution(parseResult(read(ptr, len))),
      js_log: (ptr, len) => { lastLog = read(ptr, len); },
    },
  });
  memory = instance.exports.memory;

  const args = ORDER.map(key => {
    const v = Number(input[key]);
    if (!Number.isInteger(v) || v < 0 || v > 65535) throw new Error("数値が正しくありません: " + key);
    return v;
  });

  const started = performance.now();
  let text;
  try {
    const ptr = instance.exports.solve(...args);
    text = read(ptr, instance.exports.result_len());
  } catch (err) {
    text = "error\n" + (lastLog || "計算が途中で止まりました（メモリ不足の可能性があります）: " + err.message);
  }
  return {
    ...parseResult(text),
    seconds: (performance.now() - started) / 1000,
    memoryMB: Math.round(memory.buffer.byteLength / 1024 / 1024),
  };
}

export function parseResult(text) {
  const lines = text.split("\n");
  if (lines[0] === "no_solution") return { status: "no_solution" };
  if (lines[0] !== "ok") return { status: "error", message: lines.slice(1).join("\n") };
  const [progress, quality, cp, durability] = lines[1].split(",").map(Number);
  const actions = lines[2].split(",").map(s => {
    const [name, wait] = s.split(":");
    return { name, wait: Number(wait) };
  });
  return { status: "ok", progress, quality, cp, durability, actions };
}

/** ゲームのマクロは15行まで。分けるときは、最後の行を「終わった合図」にする。 */
export function toMacros(actions) {
  const line = a => `/ac ${a.name} <wait.${a.wait}>`;
  if (actions.length <= 15) return [actions.map(line).join("\n")];
  const out = [];
  for (let i = 0; i < actions.length; i += 14) {
    const part = actions.slice(i, i + 14).map(line);
    part.push(`/echo マクロ${out.length + 1} 終了 <se.1>`);
    out.push(part.join("\n"));
  }
  return out;
}
