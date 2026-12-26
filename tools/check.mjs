// GitHub 上で、ブラウザ用に組み立てた計算プログラムが本当に動くかを確かめる
import { readFile } from "node:fs/promises";
import { runSolver, toMacros } from "../site/solver.mjs";
import { RECIPES } from "../site/recipes.mjs";

const recipe = RECIPES[Number(process.argv[2] || 0)];
const bytes = await readFile(new URL("../site/craft_macro.wasm", import.meta.url));
const r = await runSolver(bytes, { craftsmanship: 5700, control: 5400, cp: 650, level: 100, manipulation: 1, ...recipe });

console.log(`${recipe.name}: ${r.status} ${r.seconds.toFixed(1)}秒 ${r.memoryMB}MB`);
if (r.status !== "ok") throw new Error(r.message || r.status);
console.log(`工数 ${r.progress}/${recipe.maxProgress} 品質 ${r.quality}/${recipe.maxQuality}`);
const macros = toMacros(r.actions);
console.log(macros.join("\n\n"));
if (r.progress < recipe.maxProgress) throw new Error("完成していません");
if (macros.some(m => m.split("\n").length > 15)) throw new Error("15行を超えたマクロがあります");
