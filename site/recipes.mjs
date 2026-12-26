// お試し用のレシピ（数値はロドストの製作手帳で 2026-12-27 に確認）
// Lv100 の通常レシピは、計算用の係数がどれも同じ（Raphael の表で確認）
const LV100 = { recipeLevel: 100, progressDiv: 170, qualityDiv: 150, progressMod: 90, qualityMod: 75 };

export const RECIPES = [
  { name: "クラロウォルナット・フィッシングロッド", stars: 0, maxProgress: 6600, maxQuality: 12000, maxDurability: 80, needCraft: 0, needControl: 0, ...LV100 },
  { name: "コーディア材", stars: 3, maxProgress: 5130, maxQuality: 12716, maxDurability: 35, needCraft: 5380, needControl: 4650, ...LV100 },
  { name: "ピーコック・クラフターイヤリング", stars: 3, maxProgress: 10080, maxQuality: 19000, maxDurability: 70, needCraft: 5380, needControl: 4650, ...LV100 },
  { name: "コートリーラヴァー・パルチザン", stars: 4, maxProgress: 10040, maxQuality: 21200, maxDurability: 70, needCraft: 5620, needControl: 5080, ...LV100 },
];
