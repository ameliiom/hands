//! The comforts earned in Skills' own trees, with no code tie to Skills: an unlocked node gives
//! the player a vanilla tag that Hands reads, and the nodes ship as data files that extend
//! Skills' trees (`data/hands/skills/{mining,exploration,farming}.json`). Without Skills, the
//! setting `all_comforts` opens them; each comfort has its own off switch (`setting`).

/// Tags `hands.eat.<n>`: food from the inventory is eaten once hunger is below `n`.
pub const EAT: &str = "hands.eat.";
/// A right-click with a pickaxe or shovel on a dark spot places a torch.
pub const TORCH: &str = "hands.torch";
/// Tags `hands.climb.<percent>`: climbing while looking up goes this fast (150: 1.5x).
pub const CLIMB: &str = "hands.climb.";
/// A goat horn blown while sneaking calls your last ridden horse.
pub const WHISTLE: &str = "hands.whistle";
/// Three different meals in a day make you Well Fed.
pub const WELL_FED: &str = "hands.well_fed";
/// Tags `hands.magnet.<n>`: dropped items within `n` blocks drift to you.
pub const MAGNET: &str = "hands.magnet.";
/// The widest magnet, and what `all_comforts` gives.
pub const MAGNET_MAX: i32 = 6;
/// The highest hunger line, and what `all_comforts` gives.
pub const EAT_MAX: i32 = 17;
/// The fastest climb, in percent of the game's.
pub const CLIMB_MAX: i32 = 200;

/// One player's comforts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Comforts {
    /// Eat once the food level is below this (0: never).
    pub eat: i32,
    pub torch: bool,
    /// Climb speed in percent of the game's (0: the game's own).
    pub climb: i32,
    pub whistle: bool,
    /// Blocks around you dropped items drift in from (0: none).
    pub magnet: i32,
    pub well_fed: bool,
}

impl Comforts {
    pub fn of(tags: &[String], all: bool) -> Self {
        if all {
            return Comforts { eat: EAT_MAX, torch: true, climb: CLIMB_MAX, whistle: true, magnet: MAGNET_MAX, well_fed: true };
        }
        use crate::kit::comforts::{best, has};
        let best = |prefix: &str, max: i32| best(tags, prefix, max as usize) as i32;
        Comforts {
            eat: best(EAT, EAT_MAX),
            torch: has(tags, TORCH),
            climb: best(CLIMB, CLIMB_MAX),
            whistle: has(tags, WHISTLE),
            magnet: best(MAGNET, MAGNET_MAX),
            well_fed: has(tags, WELL_FED),
        }
    }

    /// The comforts left once the off switches (`setting::SWITCHES`) apply.
    pub fn switched(self, on: impl Fn(Toggle) -> bool) -> Self {
        Comforts {
            eat: if on(setting::EAT) { self.eat } else { 0 },
            torch: self.torch && on(setting::TORCH),
            climb: if on(setting::CLIMB) { self.climb } else { 0 },
            whistle: self.whistle && on(setting::WHISTLE),
            magnet: self.magnet,
            well_fed: self.well_fed,
        }
    }
}

use crate::kit::setting::Toggle;

/// Settings (Options > Mods > Hands): every comfort without Skills, then the off switches.
pub mod setting {
    use crate::kit::setting::Toggle;
    /// Off switches for comforts already earned (on by default).
    pub const EAT: Toggle = Toggle::on("auto_eat");
    pub const TORCH: Toggle = Toggle::on("torch");
    pub const CLIMB: Toggle = Toggle::on("climb");
    pub const WHISTLE: Toggle = Toggle::on("whistle");
    /// Every setting, in the order the screen shows them.
    pub const ALL: [Toggle; 5] = [crate::kit::comforts::ALL, EAT, TORCH, CLIMB, WHISTLE];
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn nothing_until_earned() {
        assert_eq!(Comforts::of(&t(&[]), false), Comforts::default());
        assert_eq!(Comforts::of(&t(&["gathering.vein.8", "hands.eat.x"]), false), Comforts::default());
    }

    #[test]
    fn comforts_read_from_tags() {
        let c = Comforts::of(&t(&["hands.eat.14", "hands.eat.17", "hands.torch"]), false);
        assert_eq!(c, Comforts { eat: 17, torch: true, ..Comforts::default() });
        assert_eq!(Comforts::of(&t(&["hands.eat.99", "hands.climb.900"]), false), Comforts { eat: EAT_MAX, climb: CLIMB_MAX, ..Comforts::default() });
        assert_eq!(Comforts::of(&t(&["hands.climb.150", "hands.whistle"]), false), Comforts { climb: 150, whistle: true, ..Comforts::default() });
        assert_eq!(Comforts::of(&t(&[]), true), Comforts { eat: 17, torch: true, climb: 200, whistle: true, magnet: 6, well_fed: true });
    }

    #[test]
    fn an_off_switch_wins_over_an_earned_comfort() {
        let all = Comforts::of(&[], true);
        assert_eq!(all.switched(|k| k != setting::EAT), Comforts { eat: 0, ..all });
        assert_eq!(all.switched(|k| k != setting::CLIMB && k != setting::WHISTLE), Comforts { climb: 0, whistle: false, ..all });
        assert_eq!(all.switched(|_| false), Comforts { magnet: MAGNET_MAX, well_fed: true, ..Comforts::default() }, "the magnet and Well Fed have no switch of their own");
        // Switches never give what wasn't earned.
        assert_eq!(Comforts::default().switched(|_| true), Comforts::default());
    }

    /// Every shipped node file, read as one text.
    fn shipped() -> String {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/hands/skills");
        let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
        files.sort();
        files.iter().map(|f| std::fs::read_to_string(f).unwrap()).collect()
    }

    /// The node files only extend Skills' trees (no tree of Hands' own), give exactly the tags
    /// Hands reads, and every comfort has a node.
    #[test]
    fn the_shipped_nodes_give_exactly_the_tags_hands_reads() {
        let text = shipped();
        assert!(!text.contains("\"title\": \"hands.tree"), "Hands defines no tree of its own");
        assert_eq!(text.matches("\"extends\": \"skills:").count(), 3);
        let given = crate::kit::comforts::tree_tags(&text);
        for tag in &given {
            let level = |p: &str, max: i32| tag.strip_prefix(p).is_some_and(|n| n.parse::<i32>().is_ok_and(|n| n <= max));
            let read = level(EAT, EAT_MAX) || level(CLIMB, CLIMB_MAX) || level(MAGNET, MAGNET_MAX) || [TORCH, WHISTLE, WELL_FED].contains(&tag.as_str());
            assert!(read, "the tree gives {tag}, which Hands never reads");
        }
        assert_eq!(Comforts::of(&given, false), Comforts::of(&[], true), "some comfort has no node, or its node stops short");
    }

    /// Every title, perk and setting shown has its line (that both languages hold the same keys
    /// is the workspace's `tools/lang_gate.py`; the shared all-comforts label is Kit's).
    #[test]
    fn every_shown_key_has_its_line() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(root.join("assets/hands/lang/en_us.json")).unwrap();
        let en: Vec<String> = text.lines().filter_map(|l| l.trim().strip_prefix('"')?.split('"').next().map(str::to_owned)).collect();
        let tree = shipped();
        let quoted =
            |field: &str| -> Vec<String> { tree.split(&format!("\"{field}\"")).skip(1).filter_map(|r| r.split('"').nth(1).map(str::to_owned)).collect() };
        for title in quoted("title") {
            assert!(en.contains(&title), "no line for {title}");
        }
        for tag in quoted("tag") {
            assert!(en.contains(&format!("skills.perk.{tag}")), "no perk line for {tag}");
        }
        for key in &setting::ALL[1..] {
            assert!(en.contains(&key.spec(crate::MOD_ID).label), "no line for the setting {}", key.key);
        }
    }
}
