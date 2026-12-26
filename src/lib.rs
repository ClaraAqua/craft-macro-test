//! Raphael の計算をブラウザから呼び出すための窓口。
//!
//! `solve` に数値を渡すと、結果を文字で返す（場所が戻り値、長さが `result_len`）。
//!   1行目: ok / no_solution / error
//!   ok のとき 2行目: 工数,品質,残りCP,残り耐久   3行目: スキル名:待ち秒数,スキル名:待ち秒数,...
//!   error のとき 2行目以降: エラーの内容

use std::sync::atomic::{AtomicUsize, Ordering};

use raphael_sim::{Action, ActionMask, Settings, SimulationState};
use raphael_solver::{AtomicFlag, MacroSolver, SolverException, SolverSettings};

/// 画面側（JavaScript）に用意してもらう関数
#[cfg(target_arch = "wasm32")]
mod js {
    #[link(wasm_import_module = "env")]
    unsafe extern "C" {
        fn js_progress(count: u32);
        fn js_solution(ptr: *const u8, len: usize);
        fn js_log(ptr: *const u8, len: usize);
    }

    pub fn progress(count: usize) {
        unsafe { js_progress(count as u32) }
    }
    pub fn solution(text: &str) {
        unsafe { js_solution(text.as_ptr(), text.len()) }
    }
    pub fn log(text: &str) {
        unsafe { js_log(text.as_ptr(), text.len()) }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod js {
    pub fn progress(_count: usize) {}
    pub fn solution(_text: &str) {}
    pub fn log(_text: &str) {}
}

#[derive(Clone, Copy, Debug)]
pub struct Input {
    // クラフターの数値（食事・薬込み）
    pub craftsmanship: u32,
    pub control: u32,
    pub cp: u32,
    pub level: u32,
    pub manipulation: bool,
    // レシピの数値
    pub recipe_level: u32,
    pub max_progress: u32,
    pub max_quality: u32,
    pub max_durability: u32,
    // 計算用の係数
    pub progress_div: u32,
    pub quality_div: u32,
    pub progress_mod: u32,
    pub quality_mod: u32,
}

/// 式は raphael-data の get_game_settings と同じ
pub fn to_settings(i: &Input) -> Settings {
    let mut base_progress = i.craftsmanship as f32 * 10.0 / i.progress_div as f32 + 2.0;
    let mut base_quality = i.control as f32 * 10.0 / i.quality_div as f32 + 35.0;
    if i.level <= i.recipe_level {
        base_progress = base_progress * i.progress_mod as f32 / 100.0;
        base_quality = base_quality * i.quality_mod as f32 / 100.0;
    }

    // マイスター専用スキル（一心不乱・クイックイノベーション）は使わない
    let mut allowed_actions = ActionMask::all()
        .remove(Action::HeartAndSoul)
        .remove(Action::QuickInnovation);
    if !i.manipulation {
        allowed_actions = allowed_actions.remove(Action::Manipulation);
    }
    if i.level < i.recipe_level + 10 {
        allowed_actions = allowed_actions.remove(Action::TrainedEye);
    }

    Settings {
        max_cp: i.cp as u16,
        max_durability: i.max_durability as u16,
        max_progress: i.max_progress as u16,
        max_quality: i.max_quality as u16,
        base_progress: base_progress as u16,
        base_quality: base_quality as u16,
        job_level: i.level as u8,
        allowed_actions,
        adversarial: false,
        backload_progress: false,
        stellar_steady_hand_charges: 0,
    }
}

fn describe(settings: &Settings, actions: &[Action]) -> String {
    let state = match SimulationState::from_macro(settings, actions) {
        Ok(state) => state,
        Err(err) => return format!("error\n出てきた手順を確かめたところ、使えない手がありました: {err:?}"),
    };
    let list: Vec<String> = actions
        .iter()
        .map(|action| format!("{}:{}", action_name(*action), action.time_cost()))
        .collect();
    format!(
        "ok\n{},{},{},{}\n{}",
        state.progress,
        state.quality,
        state.cp,
        state.durability,
        list.join(",")
    )
}

pub fn solve_text(input: &Input) -> String {
    let settings = to_settings(input);
    let solver_settings = SolverSettings {
        simulator_settings: settings,
        allow_non_max_quality_solutions: true,
    };
    let mut solver = MacroSolver::new(
        solver_settings,
        Box::new(move |actions: &[Action]| js::solution(&describe(&settings, actions))),
        Box::new(|count: usize| js::progress(count)),
        AtomicFlag::new(),
    );
    match solver.solve() {
        Ok(actions) => describe(&settings, &actions),
        Err(SolverException::NoSolution) => "no_solution".to_string(),
        Err(err) => format!("error\n{err:?}"),
    }
}

static RESULT_LEN: AtomicUsize = AtomicUsize::new(0);

#[unsafe(no_mangle)]
pub extern "C" fn result_len() -> usize {
    RESULT_LEN.load(Ordering::Relaxed)
}

#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn solve(
    craftsmanship: u32,
    control: u32,
    cp: u32,
    level: u32,
    manipulation: u32,
    recipe_level: u32,
    max_progress: u32,
    max_quality: u32,
    max_durability: u32,
    progress_div: u32,
    quality_div: u32,
    progress_mod: u32,
    quality_mod: u32,
) -> *const u8 {
    std::panic::set_hook(Box::new(|info| js::log(&info.to_string())));
    let text = solve_text(&Input {
        craftsmanship,
        control,
        cp,
        level,
        manipulation: manipulation != 0,
        recipe_level,
        max_progress,
        max_quality,
        max_durability,
        progress_div,
        quality_div,
        progress_mod,
        quality_mod,
    });
    RESULT_LEN.store(text.len(), Ordering::Relaxed);
    // 1回計算するたびに画面側で丸ごと作り直すので、解放はしない
    text.leak().as_ptr()
}

fn action_name(action: Action) -> &'static str {
    match action {
        Action::BasicSynthesis => "作業",
        Action::BasicTouch => "加工",
        Action::MasterMend => "マスターズメンド",
        Action::Observe => "経過観察",
        Action::TricksOfTheTrade => "秘訣",
        Action::WasteNot => "倹約",
        Action::Veneration => "ヴェネレーション",
        Action::StandardTouch => "中級加工",
        Action::GreatStrides => "グレートストライド",
        Action::Innovation => "イノベーション",
        Action::WasteNot2 => "長期倹約",
        Action::ByregotsBlessing => "ビエルゴの祝福",
        Action::PreciseTouch => "集中加工",
        Action::MuscleMemory => "確信",
        Action::CarefulSynthesis => "模範作業",
        Action::Manipulation => "マニピュレーション",
        Action::PrudentTouch => "倹約加工",
        Action::AdvancedTouch => "上級加工",
        Action::Reflect => "真価",
        Action::PreparatoryTouch => "下地加工",
        Action::Groundwork => "下地作業",
        Action::DelicateSynthesis => "精密作業",
        Action::IntensiveSynthesis => "集中作業",
        Action::HeartAndSoul => "一心不乱",
        Action::PrudentSynthesis => "倹約作業",
        Action::TrainedFinesse => "匠の神業",
        Action::RefinedTouch => "洗練加工",
        Action::ImmaculateMend => "パーフェクトメンド",
        Action::TrainedPerfection => "匠の絶技",
        Action::TrainedEye => "匠の早業",
        Action::QuickInnovation => "クイックイノベーション",
        Action::StellarSteadyHand => "コスモステディハンド",
        Action::RapidSynthesis => "突貫作業",
        Action::HastyTouch => "ヘイスティタッチ",
        Action::DaringTouch => "デアリングタッチ",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // クラロウォルナット・フィッシングロッド（Lv100、★なし）
    const ROD: Input = Input {
        craftsmanship: 5700,
        control: 5400,
        cp: 650,
        level: 100,
        manipulation: true,
        recipe_level: 100,
        max_progress: 6600,
        max_quality: 12000,
        max_durability: 80,
        progress_div: 170,
        quality_div: 150,
        progress_mod: 90,
        quality_mod: 75,
    };

    #[test]
    fn base_values() {
        let s = to_settings(&ROD);
        // (5700*10/170+2)*0.9 = 303.56…、(5400*10/150+35)*0.75 = 296.25
        assert_eq!((s.base_progress, s.base_quality), (303, 296));
    }

    #[test]
    fn finishes_with_full_quality() {
        let text = solve_text(&ROD);
        println!("{text}");
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], "ok");
        let nums: Vec<u32> = lines[1].split(',').map(|n| n.parse().unwrap()).collect();
        assert!(nums[0] >= ROD.max_progress);
        assert!(nums[1] >= ROD.max_quality);
    }

    #[test]
    fn reports_no_solution() {
        let weak = Input {
            craftsmanship: 100,
            cp: 50,
            ..ROD
        };
        assert_eq!(solve_text(&weak), "no_solution");
    }
}
