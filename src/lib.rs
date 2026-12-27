//! Corpse (遗体模组) — NCLR V2.2.0 WASM 内容模组。
//!
//! 玩家死亡时由服务端 `living_drops` 钩子截获掉落物：在死亡点（或附近可替换格）
//! 放置 `corpse:corpse` 遗体方块，把全部掉落（背包、盔甲、副手，最多 54 格）写入
//! 其原生 `corpse:body` 方块实体容器并取消原掉落。空手右键打开 9×6 容器界面取回。

use mod_api::*;

const CORPSE_BLOCK: &str = "corpse:corpse";
const CORPSE_MENU: &str = "corpse:corpse";
const CORPSE_BODY: &str = "corpse:body";
/// 原版 `generic_9x6` 的 54 槽；玩家掉落最多 36 背包 + 4 盔甲 + 1 副手 = 41 堆。
const CORPSE_SLOTS: usize = 54;
/// NCLR V2.2.0 `horizon_client_core::MAX_STACK_COUNT`，与堆叠模组上限一致。
const CORPSE_MAX_STACK: u32 = 10_000_000;

/// 只按方块完整 ID 精确匹配（`state_block_id` 去掉状态的方括号属性部分），禁止子串判断。
const AIR_BLOCKS: [&str; 3] = ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"];
const REPLACEABLE_BLOCKS: [&str; 4] = [
    "minecraft:air",
    "minecraft:cave_air",
    "minecraft:void_air",
    "minecraft:water",
];
const LAVA_BLOCK: &str = "minecraft:lava";

#[derive(Default)]
struct CorpseMod;
#[derive(Default)]
struct CorpsePart;

#[mod_api::horizon_part]
impl BlockPart for CorpsePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for CorpsePart {
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        if event.block != CORPSE_BLOCK {
            return None;
        }
        let slots = (0..CORPSE_SLOTS)
            .map(|slot| {
                let col = (slot % 9) as f32;
                let row = (slot / 9) as f32;
                Some(ScreenSlot {
                    position: [8.0 + 18.0 * col, 18.0 + 18.0 * row],
                    no_item_icon: None,
                })
            })
            .collect();
        Some(Screen {
            width: 176.0,
            height: 222.0,
            slots,
            inventory_x: 8.0,
            inventory_y: 138.0,
            ..Default::default()
        })
    }
}

fn state_is_block(host: &dyn ServerHost, state: BlockState, id: &str) -> bool {
    host.block_state_string(state)
        .is_some_and(|text| text.split('[').next() == Some(id))
}

fn is_air(host: &dyn ServerHost, state: BlockState) -> bool {
    AIR_BLOCKS.iter().any(|id| state_is_block(host, state, id))
}

fn is_replaceable(host: &dyn ServerHost, state: BlockState) -> bool {
    REPLACEABLE_BLOCKS
        .iter()
        .any(|id| state_is_block(host, state, id))
}

fn find_corpse_spot(
    host: &mut dyn ServerHost,
    level: LevelRef,
    origin: [i32; 3],
) -> Option<([i32; 3], BlockState)> {
    let origin_state = level.block_state(host, origin)?;
    if is_replaceable(host, origin_state) {
        return Some((origin, origin_state));
    }
    if state_is_block(host, origin_state, LAVA_BLOCK) {
        // 掉进岩浆：先找附近空气/水，避免遗体落在岩浆里；找不到才原地替换岩浆（方块防火）。
        if let Some(found) = search_nearby(host, level, origin, 4, &[0, 1, 2, 3, 4, -1, -2], true) {
            return Some(found);
        }
        return Some((origin, origin_state));
    }
    search_nearby(host, level, origin, 2, &[0, 1, -1, 2, -2], false)
}

fn search_nearby(
    host: &mut dyn ServerHost,
    level: LevelRef,
    origin: [i32; 3],
    radius: i32,
    vertical_order: &[i32],
    air_only: bool,
) -> Option<([i32; 3], BlockState)> {
    for &dy in vertical_order {
        for r in 0..=radius {
            for dx in -r..=r {
                for dz in -r..=r {
                    if dx.abs().max(dz.abs()) != r {
                        continue;
                    }
                    let pos = [origin[0] + dx, origin[1] + dy, origin[2] + dz];
                    let Some(state) = level.block_state(host, pos) else {
                        continue;
                    };
                    let allowed = if air_only {
                        is_air(host, state)
                    } else {
                        is_replaceable(host, state)
                    };
                    if allowed {
                        return Some((pos, state));
                    }
                }
            }
        }
    }
    None
}

fn restore_block(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    old_state: BlockState,
) -> bool {
    let flags = BlockUpdateFlags::NEIGHBORS
        | BlockUpdateFlags::CLIENTS
        | BlockUpdateFlags::SKIP_BLOCK_ENTITY_SIDE_EFFECTS;
    matches!(level.set_block(host, pos, old_state, flags), Ok(true))
}

fn corpse_items_data(host: &dyn Host, stacks: &[ItemStack]) -> Option<Compound> {
    let mut entries = Vec::with_capacity(stacks.len());
    for (slot, stack) in stacks.iter().enumerate() {
        let mut entry = stack.to_nbt(host)?;
        entry.insert("Slot".into(), Tag::Byte(slot as i8));
        entries.push(Tag::Compound(entry));
    }
    let mut data = Compound::new();
    data.insert("Items".into(), Tag::List(entries));
    Some(data)
}

#[mod_api::horizon_mod]
impl Hooks for CorpseMod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        let kind = r
            .block_entity_type(CORPSE_BODY)
            .blocks(&[CORPSE_BLOCK])
            .build();
        r.block_entity_part(&kind, CorpsePart)
            .expect("corpse:body must be a native block entity type");
        let block = r.block_key(CORPSE_BLOCK);
        r.block_container(
            &block,
            ModContainer {
                slots: CORPSE_SLOTS,
                menu: Some(CORPSE_MENU.to_string()),
                ..Default::default()
            },
        );
    }

    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        // 只接管玩家死亡；生物/盔甲架保持原版掉落。
        if event.player.is_none() {
            return Flow::Continue;
        }
        let drop_count = event.drops.len();
        if drop_count > CORPSE_SLOTS {
            return Flow::Continue;
        }
        let stacks: Vec<ItemStack> = event.drops.iter().map(|drop| drop.stack.clone()).collect();
        let max_count = stacks.iter().map(ItemStack::count).max().unwrap_or(1);
        if max_count > CORPSE_MAX_STACK {
            return Flow::Continue;
        }

        let entity = host.entity(event.entity).or_else(|| {
            event
                .player
                .and_then(|uuid| host.entity_by_uuid(EntityUuid(uuid)))
        });
        // 实体句柄不可用时，退回当前 hook 所在维度的关卡句柄；非空掉落还可用掉落坐标定位。
        let level = match entity.and_then(|entity| entity.level(host)) {
            Some(level) => level,
            None => match host.level(host.dimension()) {
                Some(level) => level,
                None => return Flow::Continue,
            },
        };
        let position = entity
            .and_then(|entity| entity.position(host))
            .or_else(|| event.drops.first().map(|drop| drop.position));
        let Some(position) = position else {
            return Flow::Continue;
        };
        let origin = [
            position[0].floor() as i32,
            position[1].floor() as i32,
            position[2].floor() as i32,
        ];
        let Some(corpse_state) = host.block_state_id(CORPSE_BLOCK) else {
            return Flow::Continue;
        };
        let Some((pos, old_state)) = find_corpse_spot(host, level, origin) else {
            return Flow::Continue;
        };

        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        if !matches!(
            level.set_block(host, pos, corpse_state, flags),
            Ok(true)
        ) {
            return Flow::Continue;
        }
        let Some(corpse) = host.block_entity(level, pos) else {
            restore_block(host, level, pos, old_state);
            return Flow::Continue;
        };
        let Some(items_data) = corpse_items_data(host, &stacks) else {
            restore_block(host, level, pos, old_state);
            return Flow::Continue;
        };

        // 用存档 Items NBT 写入全部堆叠（含超过原版 64 的堆叠模组大堆叠），
        // 并在同一事务中为容器设置对应堆叠上限；任何一步失败整体回滚。
        // 空背包 / keepInventory 死亡也生成空遗体，因此没有堆叠时无需写 Items。
        let stored = host.transaction(move |host, tx| {
            if stacks.is_empty() {
                return Ok(());
            }
            if max_count > 64 {
                let Some(container) = level.capability(host, &ITEMS, pos, None) else {
                    return Err(());
                };
                if !container.set_max_stack_size(host, tx, max_count) {
                    return Err(());
                }
            }
            match corpse.replace_data(host, items_data) {
                Ok(true) => {}
                Ok(false) | Err(_) => return Err(()),
            }
            // 引擎对 Items 做存档等价校验；任何一组未被解码进容器槽就整体回退，
            // 绝不出现“方块已放好但容器是空的”吞物品情况。
            for (slot, original) in stacks.iter().enumerate() {
                match corpse.item_slot(host, slot as u32) {
                    Ok(Some(stored))
                        if stored.count() == original.count()
                            && stored.same_item(original)
                            && stored.same_components(original) => {}
                    Ok(_) | Err(_) => return Err(()),
                }
            }
            Ok(())
        });
        if stored.is_err() {
            restore_block(host, level, pos, old_state);
            return Flow::Continue;
        }

        let title = match entity.and_then(|entity| entity.name(host)).filter(|name| !name.is_empty()) {
            Some(name) => format!("遗体 · {name}"),
            None => "遗体".to_string(),
        };
        if let Some(named) = host.block_entity(level, pos) {
            named.set_name(host, Some(&title)).unwrap_or(false);
        }

        event.drops.clear();
        Flow::Cancel
    }
}