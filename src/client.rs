//! The client, in the game's own pictures only:
//! - a tool about to break blinks in its hotbar slot with the game's slot highlight (the white
//!   square a hovered slot shows), half a second on, half off;
//! - holding food, the hunger bar's shanks it would fill blink (full shank sprites over the bar);
//! - a food's tooltip shows how many shanks it fills, as the hunger bar draws them.
use crate::rules;
use mod_api::{ClientHost, DrawContext, EquipmentSlot, GameMode, Host, ItemStack, TooltipComponentDrawEvent, TooltipComponentEvent};
#[allow(unused_imports)]
use mod_api::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering};

/// The hotbar slots to blink (bits 0 to 8), as the server last said.
static WORN: AtomicU32 = AtomicU32::new(0);
/// Client ticks, for the blink.
static TICKS: AtomicU32 = AtomicU32::new(0);

pub fn worn(bits: u32) {
    WORN.store(bits & 0x1FF, Ordering::Relaxed);
}

pub fn tick() {
    TICKS.fetch_add(1, Ordering::Relaxed);
}

/// Where hotbar slot `slot`'s item sits on a GUI of `size`: vanilla's hotbar is 182 wide, centred,
/// 22 high at the bottom, with 16-pixel items from 3 in and 20 apart.
pub fn slot_rect(size: [f32; 2], slot: u32) -> [f32; 4] {
    [size[0] / 2.0 - 91.0 + 3.0 + slot as f32 * 20.0, size[1] - 19.0, 16.0, 16.0]
}

pub fn draw(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    if !rules::blink_on(TICKS.load(Ordering::Relaxed)) {
        return;
    }
    let size = draw.size();
    let bits = WORN.load(Ordering::Relaxed);
    for slot in (0..9).filter(|s| bits & 1 << s != 0) {
        draw.fill(slot_rect(size, slot), 0x80FF_FFFF);
    }
    food_bar(host, draw, size);
}

const FULL: &str = "hud/food_full";
const HALF: &str = "hud/food_half";

/// Where shank `i` (0 the rightmost) of the hunger bar sits: vanilla draws ten 9-pixel icons 8
/// apart, leftward from the hotbar's right end, 39 above the bottom.
pub fn shank_rect(size: [f32; 2], i: i32) -> [f32; 4] {
    [size[0] / 2.0 + 91.0 - i as f32 * 8.0 - 9.0, size[1] - 39.0, 9.0, 9.0]
}

/// The nutrition of a food stack, from its food component; None for anything else.
fn nutrition(host: &dyn Host, stack: &ItemStack) -> Option<i32> {
    let id = mod_api::ComponentId::new("minecraft:food")?;
    match mod_api::ItemResource::of(stack).value(host, &id)?.get("nutrition")? {
        mod_api::Tag::Int(n) => Some(*n),
        _ => None,
    }
}

/// Holding food in survival or adventure: the shanks it would fill blink on the hunger bar.
fn food_bar(host: &dyn ClientHost, draw: &mut dyn DrawContext, size: [f32; 2]) {
    let read: &dyn Host = host;
    let Some(p) = host.local_player() else { return };
    if !matches!(p.game_mode(read), Some(GameMode::Survival | GameMode::Adventure)) {
        return;
    }
    let Some(living) = read.living(p.entity()) else { return };
    let held = [EquipmentSlot::MainHand, EquipmentSlot::OffHand].into_iter().filter_map(|s| living.equipment(read, s)).find_map(|s| nutrition(read, &s));
    let (Some(n), Some(level)) = (held, p.food(read).map(|f| f.level)) else { return };
    let Some((from, to)) = rules::fills(level, n) else { return };
    for half in from..=to {
        // Half-shank positions 2i+1 and 2i+2 share shank i; the last odd one is a half.
        if half % 2 == 0 || half == to {
            let i = (half - 1) / 2;
            draw.sprite(if half % 2 == 0 { FULL } else { HALF }, [0.0, 0.0, 9.0, 9.0], shank_rect(size, i), None);
        }
    }
}

/// The tooltip part on every food: one row of shanks, as many as it fills.
#[derive(Clone)]
pub struct FoodValue;

#[mod_api::horizon_part]
impl mod_api::ItemPart for FoodValue {
    fn tooltip_component(&self, host: &dyn ClientHost, event: &mut TooltipComponentEvent<'_>) -> Option<[f32; 2]> {
        let n = nutrition(host, event.stack).filter(|n| *n > 0)?;
        Some([((n + 1) / 2) as f32 * 9.0, 10.0])
    }

    fn tooltip_component_draw(&self, host: &dyn ClientHost, event: &mut TooltipComponentDrawEvent<'_>) {
        let Some(n) = nutrition(host, event.stack).filter(|n| *n > 0) else { return };
        let [x, y] = event.origin;
        for i in 0..(n + 1) / 2 {
            let sprite = if 2 * i + 2 <= n { FULL } else { HALF };
            event.draw.sprite(sprite, [0.0, 0.0, 9.0, 9.0], [x + i as f32 * 9.0, y, 9.0, 9.0], None);
        }
    }
}

/// The vanilla foods that get the tooltip (a part is attached by item).
pub const FOODS: [&str; 40] = [
    "minecraft:apple", "minecraft:baked_potato", "minecraft:beef", "minecraft:beetroot", "minecraft:beetroot_soup",
    "minecraft:bread", "minecraft:carrot", "minecraft:chicken", "minecraft:chorus_fruit", "minecraft:cod",
    "minecraft:cooked_beef", "minecraft:cooked_chicken", "minecraft:cooked_cod", "minecraft:cooked_mutton", "minecraft:cooked_porkchop",
    "minecraft:cooked_rabbit", "minecraft:cooked_salmon", "minecraft:cookie", "minecraft:dried_kelp", "minecraft:enchanted_golden_apple",
    "minecraft:glow_berries", "minecraft:golden_apple", "minecraft:golden_carrot", "minecraft:honey_bottle", "minecraft:melon_slice",
    "minecraft:mushroom_stew", "minecraft:mutton", "minecraft:poisonous_potato", "minecraft:porkchop", "minecraft:potato",
    "minecraft:pufferfish", "minecraft:pumpkin_pie", "minecraft:rabbit", "minecraft:rabbit_stew", "minecraft:rotten_flesh",
    "minecraft:salmon", "minecraft:spider_eye", "minecraft:suspicious_stew", "minecraft:sweet_berries", "minecraft:tropical_fish",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shanks_sit_on_the_hunger_bar_from_the_right() {
        let size = [427.0, 240.0];
        let right = shank_rect(size, 0);
        assert_eq!(right[0] + right[2], 427.0 / 2.0 + 91.0);
        assert_eq!(shank_rect(size, 9)[0], right[0] - 72.0);
        assert_eq!(right[1], 201.0);
    }

    #[test]
    fn slots_sit_on_the_hotbar() {
        let size = [427.0, 240.0];
        let first = slot_rect(size, 0);
        let last = slot_rect(size, 8);
        assert_eq!(first[0], 427.0 / 2.0 - 88.0);
        assert_eq!(last[0] - first[0], 160.0);
        assert_eq!(first[1] + first[3], 237.0);
    }
}
